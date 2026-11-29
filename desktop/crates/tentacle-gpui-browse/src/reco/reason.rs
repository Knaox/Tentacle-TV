//! LA raison d'un titre recommandé, en mots : le moteur choisit la phrase (`ReasonText`, clé de
//! l'espace `reco` et son paramètre), l'écran la dit dans la langue courante.
use gpui::{Div, HighlightStyle, StyledText, div, prelude::*, px};
use tentacle_client::{ReasonText, RecoCard, RecoPhrase, RecoPhraseValue, reco_elision};
use tentacle_gpui_kit::i18n;
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};

/// La phrase finale dans la langue de l'interface : le français s'élide (`localeText`).
pub fn in_locale(text: String) -> String {
    reco_elision::locale_text(&text, Some(i18n::current_lang().code()))
}

/// Une phrase du moteur (`recoWhyText`), traduite de l'intérieur vers l'extérieur ; une clé absente
/// prend son repli (le nom d'un genre). Pays et langues : leur code, faute de noms localisés.
fn phrase_raw(phrase: &RecoPhrase) -> String {
    let key = format!("reco:{}", phrase.key);
    let params: Vec<(&str, String)> = phrase
        .params
        .iter()
        .map(|param| {
            let value = match &param.value {
                RecoPhraseValue::Text(text) => text.clone(),
                RecoPhraseValue::Phrase(inner) => phrase_raw(inner),
                RecoPhraseValue::Region(code) | RecoPhraseValue::Language(code) => code.to_uppercase(),
            };
            (param.name.as_str(), value)
        })
        .collect();
    let said = if params.is_empty() {
        i18n::tr(&key)
    } else {
        i18n::tr_with(&key, &params)
    };
    match &phrase.fallback {
        Some(fallback) if said == key || said.is_empty() => fallback.clone(),
        _ => said,
    }
}

pub fn phrase_words(phrase: &RecoPhrase) -> String {
    in_locale(phrase_raw(phrase))
}

/// La raison d'une carte : la structurée d'abord, sinon l'historique.
pub fn card_words(why: Option<&RecoPhrase>, reason: Option<&ReasonText>) -> Option<String> {
    why.map(phrase_words).or_else(|| reason.map(reason_words))
}

/// La phrase ; la valeur se traduit d'abord par sa clé (`genreLabel_28`), sinon telle quelle.
pub fn reason_words(reason: &ReasonText) -> String {
    let key = format!("reco:{}", reason.key);
    let Some(name) = reason.param_name.as_deref() else {
        return i18n::tr(&key);
    };
    let translated = reason.param_key.as_deref().and_then(|param_key| {
        let full = format!("reco:{param_key}");
        let said = i18n::tr(&full);
        (said != full && !said.is_empty()).then_some(said)
    });
    let value = translated.or_else(|| reason.param_value.clone()).unwrap_or_default();
    in_locale(i18n::tr_with(&key, &[(name, value)]))
}

/// La ligne sous une carte (`RecoReasonText`) : « 92 % pour vous » à l'accent, puis la raison, au ton
/// tertiaire, deux lignes au plus ; rien plutôt qu'une phrase creuse.
pub fn reason_line(card: &RecoCard) -> Option<Div> {
    let words = card_words(card.why.as_ref(), card.reason.as_ref());
    if words.is_none() && card.match_percent.is_none() {
        return None;
    }
    let p = theme::palette();
    let accent = match theme::mode() {
        theme::ThemeMode::Dark => p.brand_accent,
        // Sur le papier, le rose de marque tombait à 4,1:1 en 12 px : sa nuance profonde.
        theme::ThemeMode::Light => p.brand_accent_dark,
    };
    let matched = card
        .match_percent
        .map(|percent| i18n::tr_with("reco:spotlightMatch", &[("match", format!("{}", percent as i64))]));
    let text = match (&matched, &words) {
        (Some(matched), Some(words)) => format!("{matched} · {words}"),
        (Some(matched), None) => matched.clone(),
        (None, Some(words)) => words.clone(),
        (None, None) => return None,
    };
    let accented = matched.map_or(0, |matched| matched.len());
    let highlight = HighlightStyle {
        color: Some(accent.into()),
        font_weight: Some(WEIGHT_SEMIBOLD),
        ..Default::default()
    };
    let highlights = (accented > 0).then_some((0..accented, highlight));
    let styled = StyledText::new(text).with_highlights(highlights);
    Some(
        div()
            .mt(px(2.0))
            .text_size(px(12.0))
            .line_height(px(16.0))
            .text_color(p.text_tertiary)
            .line_clamp(2)
            .text_ellipsis()
            .child(styled),
    )
}
