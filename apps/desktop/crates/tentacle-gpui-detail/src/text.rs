//! L'INTERLETTRAGE du CSS (`letter-spacing`, `tracking-*`), que GPUI ne sait pas rendre : la ligne
//! est mise en forme d'un trait (crénage compris), puis chaque glyphe est peint à sa place, décalé de
//! l'écart du CSS — ajouté APRÈS chaque caractère, le dernier compris, comme le fait le navigateur.
//! Un titre de plusieurs lignes se coupe aux mots, à la largeur donnée (`tracked_lines`).
//!
//! La mise en forme demande le système de texte de la FENÊTRE : la page le pose au début de son
//! rendu (`begin`), les éléments le lisent — sans le faire descendre dans chaque signature.
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{
    Bounds, Div, Font, FontWeight, Hsla, Pixels, Rgba, ShapedLine, SharedString, TextRun, Window, WindowTextSystem,
    canvas, div, font, point, prelude::*, px,
};
use tentacle_gpui_kit::theme;

/// Un texte coupé : lui, son corps, sa graisse et son interlettrage, la place, les lignes au plus.
type Cut = (String, [u32; 4], usize);
/// Les coupes gardées : les résumés d'une saison qui défile ne se recoupent pas à chaque image.
const CUTS: usize = 256;

thread_local! {
    static KNOWN: RefCell<HashMap<Cut, Rc<Vec<String>>>> = RefCell::default();
    static SHAPER: RefCell<Option<Rc<WindowTextSystem>>> = const { RefCell::new(None) };
}

/// À appeler au début du rendu d'une page : le système de texte de sa fenêtre.
pub fn begin(window: &Window) {
    SHAPER.with(|shaper| *shaper.borrow_mut() = Some(window.text_system().clone()));
}

/// Une fonte posée : famille, graisse, corps, interligne, interlettrage (en points), encre.
#[derive(Clone, Copy)]
pub struct Face {
    pub family: &'static str,
    pub weight: FontWeight,
    pub size: f32,
    pub line_height: f32,
    pub tracking: f32,
    pub color: Rgba,
}

impl Face {
    /// La fonte de TEXTE (Figtree).
    pub fn text(size: f32, line_height: f32, weight: FontWeight, tracking: f32, color: Rgba) -> Self {
        Self {
            family: theme::FONT_TEXT,
            weight,
            size,
            line_height,
            tracking,
            color,
        }
    }

    fn font(&self) -> Font {
        Font {
            weight: self.weight,
            // Les emoji en couleur sous Linux (M-6 de la vague 4M : `theme::emoji`).
            fallbacks: tentacle_gpui_kit::theme::emoji::fallbacks(),
            ..font(self.family)
        }
    }

    fn shape(&self, text: &str) -> Option<ShapedLine> {
        let shaper = SHAPER.with(|shaper| shaper.borrow().clone())?;
        let run = TextRun {
            len: text.len(),
            font: self.font(),
            color: Hsla::from(self.color),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        Some(shaper.shape_line(SharedString::from(text.to_owned()), px(self.size), &[run], None))
    }

    /// Le repli sans système de texte (jamais au rendu d'une page) : le texte nu, sans interlettrage.
    fn plain(&self, text: &str) -> Div {
        div()
            .flex_none()
            .font_family(self.family)
            .font_weight(self.weight)
            .text_size(px(self.size))
            .line_height(px(self.line_height))
            .text_color(self.color)
            .whitespace_nowrap()
            .child(SharedString::from(text.to_owned()))
    }
}

fn glyph_count(line: &ShapedLine) -> usize {
    line.runs.iter().map(|run| run.glyphs.len()).sum()
}

/// La largeur d'une ligne posée avec son interlettrage (l'écart suit aussi le dernier caractère).
fn tracked_width(line: &ShapedLine, tracking: f32) -> f32 {
    f32::from(line.width) + glyph_count(line) as f32 * tracking
}

/// Une ligne déjà mise en forme, peinte glyphe à glyphe.
fn painted(line: ShapedLine, face: Face) -> Div {
    let width = tracked_width(&line, face.tracking).max(0.0);
    let color = Hsla::from(face.color);
    div().flex_none().w(px(width)).h(px(face.line_height)).child(
        canvas(
            |_, _, _| (),
            move |bounds: Bounds<Pixels>, (), window, _| {
                // Comme `ShapedLine::paint` : la ligne centrée dans son interligne.
                let padding = (px(face.line_height) - line.ascent - line.descent) / 2.0;
                let baseline = bounds.origin + point(px(0.0), padding + line.ascent);
                let mut index = 0usize;
                for run in &line.runs {
                    for glyph in &run.glyphs {
                        let shift = point(glyph.position.x + px(index as f32 * face.tracking), glyph.position.y);
                        let _ = window.paint_glyph(baseline + shift, run.font_id, glyph.id, line.font_size, color);
                        index += 1;
                    }
                }
            },
        )
        .size_full(),
    )
}

/// `text` sur UNE ligne, à l'interlettrage du CSS.
pub fn tracked(text: &str, face: Face) -> Div {
    match face.shape(text) {
        Some(line) => painted(line, face),
        None => face.plain(text),
    }
}

/// Les lignes d'un texte coupé aux MOTS à `max_width`, `max_lines` au plus — la dernière finit
/// par « … » s'il en restait (`line-clamp` : rognée au caractère pour leur faire place).
fn wrap(text: &str, face: Face, max_width: f32, max_lines: usize) -> Vec<String> {
    let fits = |candidate: &str| {
        face.shape(candidate)
            .is_none_or(|line| tracked_width(&line, face.tracking) <= max_width)
    };
    let mut lines: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut words = text.split_whitespace().peekable();
    while let Some(word) = words.next() {
        let candidate = if current.is_empty() {
            word.to_owned()
        } else {
            format!("{current} {word}")
        };
        if current.is_empty() || fits(&candidate) {
            current = candidate;
        } else {
            lines.push(std::mem::replace(&mut current, word.to_owned()));
        }
        if lines.len() + 1 == max_lines && words.peek().is_some() {
            // La dernière ligne permise : ses mots comme sur toute ligne, puis les points de
            // suspension — s'ils ne tiennent pas, elle perd ses derniers CARACTÈRES (le navigateur
            // coupe « sa famill… », pas au mot).
            let mut last = current.clone();
            let mut clipped = false;
            for word in words.by_ref() {
                let candidate = format!("{last} {word}");
                if fits(&candidate) {
                    last = candidate;
                } else {
                    clipped = true;
                    break;
                }
            }
            if clipped {
                while !last.is_empty() && !fits(&format!("{}…", last.trim_end())) {
                    last.pop();
                }
                last = format!("{}…", last.trim_end());
            }
            lines.push(last);
            return lines;
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

/// `wrap`, une fois par texte et par place.
fn cut(text: &str, face: Face, max_width: f32, max_lines: usize) -> Rc<Vec<String>> {
    let shape = [face.size, face.weight.0, face.tracking, max_width].map(f32::to_bits);
    let key = (text.to_owned(), shape, max_lines);
    if let Some(lines) = KNOWN.with_borrow(|known| known.get(&key).cloned()) {
        return lines;
    }
    let lines = Rc::new(wrap(text, face, max_width, max_lines));
    KNOWN.with_borrow_mut(|known| {
        if known.len() >= CUTS {
            known.clear();
        }
        known.insert(key, lines.clone());
    });
    lines
}

/// Un texte sur plusieurs lignes à l'interlettrage du CSS : coupé aux mots, `max_lines` au plus.
pub fn tracked_lines(text: &str, face: Face, max_width: f32, max_lines: usize) -> Div {
    div().flex().flex_col().items_start().children(
        cut(text, face, max_width, max_lines)
            .iter()
            .map(|line| tracked(line, face)),
    )
}
