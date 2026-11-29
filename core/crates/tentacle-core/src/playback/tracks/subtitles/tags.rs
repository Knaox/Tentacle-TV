//! Le texte d'une réplique de sous-titre (WebVTT servi par Jellyfin), découpé
//! en lignes de segments stylés.
//!
//! Portage à l'identique de `tokenizeCueText` (`subtitles/tags.ts`, shared).
//! Jellyfin convertit les pistes SRT / ASS en WebVTT côté serveur mais laisse
//! fuiter le balisage source tel quel dans le texte des répliques :
//! - balises HTML des SRT (`<i>`, `<b>`, `<font color=…>`) ;
//! - tags override ASS entre accolades (`{\an8}`, `{\i1}`, `{\pos(960,80)}`…).
//!
//! On INTERPRÈTE ce qui a un sens à l'écran — gras, italique, souligné, et
//! l'ancrage vertical (`{\an7-9}` → haut, `{\an4-6}` → milieu) — et on retire
//! proprement tout le reste (couleurs, position au pixel, karaoké, fondus…) :
//! rien ne s'affiche jamais en « code brut ».

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::tag_rules::{AssTag, HtmlTag, ass_tag, decode_entities, html_tag, next_token, unescape_ass};
use crate::text::is_js_whitespace;

/// Un segment de style homogène. Un drapeau n'est posé que s'il est actif
/// (objets compacts, comparaison simple) : `true`, ou absent.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SubtitleSegment {
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub bold: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub italic: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub underline: Option<bool>,
}

/// Ancrage vertical d'une réplique à l'écran (ASS `\an` / `\a`, ou réglage VTT `line:%`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum SubtitleAnchor {
    Top,
    Middle,
    Bottom,
}

/// Le texte découpé : ses lignes, et l'ancrage qu'un tag `{\anX}` / `{\aX}`
/// demande (absent : pas d'override).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TokenizedCueText {
    pub lines: Vec<Vec<SubtitleSegment>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub anchor: Option<SubtitleAnchor>,
}

/// L'état du découpage : les lignes en cours, le style courant, l'ancrage.
struct Tokenizer {
    lines: Vec<Vec<SubtitleSegment>>,
    bold: bool,
    italic: bool,
    underline: bool,
    anchor: Option<SubtitleAnchor>,
}

impl Tokenizer {
    /// Ajoute du texte à la ligne courante, fusionné si le style n'a pas changé.
    fn push_text(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        let (bold, italic, underline) = (self.bold, self.italic, self.underline);
        let Some(line) = self.lines.last_mut() else {
            return;
        };
        let same_style = |segment: &SubtitleSegment| {
            segment.bold.unwrap_or(false) == bold
                && segment.italic.unwrap_or(false) == italic
                && segment.underline.unwrap_or(false) == underline
        };
        match line.last_mut() {
            Some(previous) if same_style(previous) => previous.text.push_str(text),
            _ => line.push(SubtitleSegment {
                text: text.to_owned(),
                bold: bold.then_some(true),
                italic: italic.then_some(true),
                underline: underline.then_some(true),
            }),
        }
    }

    /// Du texte entre deux balises : résidus ASS (`\N`, `\n`, `\h`), puis entités.
    fn emit_text(&mut self, run: &str) {
        if run.is_empty() {
            return;
        }
        let cleaned = decode_entities(&unescape_ass(run));
        for (index, part) in cleaned.split('\n').enumerate() {
            if index > 0 {
                self.lines.push(Vec::new());
            }
            self.push_text(part);
        }
    }

    /// Un bloc `{…}` : chaque tag suit un backslash ; `{commentaire}` : retiré.
    fn apply_ass_block(&mut self, inner: &str) {
        for tag in inner.split('\\').skip(1) {
            match ass_tag(tag) {
                // Un seul `\an` par évènement en ASS : le PREMIER rencontré gagne (libass).
                Some(AssTag::Anchor(anchor)) => self.anchor = self.anchor.or(Some(anchor)),
                Some(AssTag::Bold(on)) => self.bold = on,
                Some(AssTag::Italic(on)) => self.italic = on,
                Some(AssTag::Underline(on)) => self.underline = on,
                // `\r` / `\rStyle` : retour au style de base (l'ancrage, lui, reste).
                Some(AssTag::Reset) => (self.bold, self.italic, self.underline) = (false, false, false),
                // Le reste (`\pos`, `\move`, `\c&H…&`, `\fad`, `\fs`, `\k…`, `\blur`…) : retiré.
                None => {}
            }
        }
    }

    /// Une balise `<…>` : b / i / u interprétées, `<br>` = saut de ligne, le reste
    /// retiré (`<c.classe>`, `<v Nom>`, `<font>`, `<ruby>`, horodatages de karaoké…).
    fn apply_html_tag(&mut self, token: &str) {
        match html_tag(token) {
            Some(HtmlTag::Bold(on)) => self.bold = on,
            Some(HtmlTag::Italic(on)) => self.italic = on,
            Some(HtmlTag::Underline(on)) => self.underline = on,
            Some(HtmlTag::LineBreak) => self.lines.push(Vec::new()),
            None => {}
        }
    }
}

/// Retire les blancs des deux bouts d'une ligne en gardant ceux d'ENTRE les
/// segments (« mot <i>x</i> » garde son espace) ; un segment devenu vide part.
fn trim_line(mut line: Vec<SubtitleSegment>) -> Vec<SubtitleSegment> {
    let mut start = 0;
    while let Some(first) = line.get_mut(start) {
        first.text = first.text.trim_start_matches(is_js_whitespace).to_owned();
        if !first.text.is_empty() {
            break;
        }
        start += 1;
    }
    line.drain(..start);
    while let Some(last) = line.last_mut() {
        last.text.truncate(last.text.trim_end_matches(is_js_whitespace).len());
        if !last.text.is_empty() {
            break;
        }
        line.pop();
    }
    line
}

/// Découpe le texte brut d'une réplique en lignes de segments stylés, avec son ancrage.
pub fn tokenize_cue_text(raw: &str) -> TokenizedCueText {
    let mut tokenizer = Tokenizer {
        lines: vec![Vec::new()],
        bold: false,
        italic: false,
        underline: false,
        anchor: None,
    };
    let mut last = 0;
    while let Some((start, end)) = next_token(raw, last) {
        tokenizer.emit_text(&raw[last..start]);
        let token = &raw[start..end];
        if token.starts_with('{') {
            tokenizer.apply_ass_block(&token[1..token.len() - 1]);
        } else {
            tokenizer.apply_html_tag(token);
        }
        last = end;
    }
    tokenizer.emit_text(&raw[last..]);
    TokenizedCueText {
        lines: tokenizer
            .lines
            .into_iter()
            .map(trim_line)
            .filter(|line| !line.is_empty())
            .collect(),
        anchor: tokenizer.anchor,
    }
}
