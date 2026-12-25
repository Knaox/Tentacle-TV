//! LES MESURES d'une scène d'extension, toutes PURES : la tête de la page tient d'abord, puis la bande et les
//! boutons ; c'est le texte qui cède dans une petite fenêtre.

/// L'écart de deux vignettes, et la place de l'anneau de la vignette choisie.
pub const STRIP_GAP: f32 = 12.0;
pub const RING: f32 = 6.0;
/// Une vignette n'est jamais plus large ; une fenêtre ordinaire en montre tant.
const THUMB_MAX: f32 = 214.0;
const THUMBS: usize = 6;
/// Sous l'image d'une vignette : l'écart et son nom.
pub const THUMB_FOOT: f32 = 8.0 + 20.0;
/// Une ligne de texte.
pub const LINE: f32 = 25.0;
/// La part de la fenêtre qu'une scène prend : la suite de la page se devine dessous.
const SHARE: f32 = 0.94;
const LOWEST: f32 = 540.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub height: f32,
    pub thumb: f32,
    pub visible: usize,
    pub strip_top: f32,
    pub foot: f32,
    pub title_lines: usize,
    pub text_lines: usize,
}

/// La hauteur d'une scène dans une page de `window` points.
pub fn height(window: f32) -> f32 {
    (window * SHARE).max(LOWEST).round()
}

/// `content` : la largeur utile ; `window` : la hauteur de la page ; `head` : ce que la tête prend ; `line` : une ligne
/// du titre ; `slides` : ce que la bande porte (une seule diapositive n'en a pas).
pub fn layout(content: f32, window: f32, head: f32, line: f32, slides: usize) -> Layout {
    let height = height(window);
    let (strip_top, foot) = if window < 700.0 { (20.0, 18.0) } else { (28.0, 26.0) };
    let shown = if slides > 1 { slides } else { 0 };
    let room = ((content + STRIP_GAP) / (THUMB_MAX + STRIP_GAP)).floor() as usize;
    let visible = room.max(THUMBS).min(shown);
    let thumb = if visible == 0 {
        0.0
    } else {
        ((content - STRIP_GAP * (visible - 1) as f32) / visible as f32).min(THUMB_MAX)
    };
    let strip = if visible == 0 {
        0.0
    } else {
        strip_top + thumb * 9.0 / 16.0 + THUMB_FOOT
    };
    // Le surtitre, les faits, les boutons sont toujours là.
    let words = height - head - 24.0 - (22.0 + 40.0 + 74.0) - strip - foot;
    let title_lines = if words >= 2.0 * line + 12.0 + LINE { 2 } else { 1 };
    let left = words - title_lines as f32 * line - 12.0;
    Layout {
        height,
        thumb,
        visible,
        strip_top,
        foot,
        title_lines,
        text_lines: ((left / LINE).floor().max(0.0) as usize).min(3),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_strip_and_the_buttons_are_whole_in_every_window() {
        for (content, window, line) in [(1140.0, 900.0, 104.0), (812.0, 600.0, 62.0), (2300.0, 1300.0, 130.0)] {
            for slides in [1, 2, 6, 10] {
                let at = layout(content, window, 170.0, line, slides);
                let strip = if at.visible == 0 {
                    0.0
                } else {
                    at.strip_top + at.thumb * 9.0 / 16.0 + THUMB_FOOT
                };
                let used = 170.0 + 136.0 + at.title_lines as f32 * line + at.text_lines as f32 * LINE + strip + at.foot;
                assert!(used <= at.height + 1.0, "{content}×{window}, {slides} : {at:?}");
            }
        }
    }

    #[test]
    fn a_single_slide_has_no_strip() {
        assert_eq!(layout(1140.0, 900.0, 170.0, 104.0, 1).visible, 0);
        assert_eq!(layout(1140.0, 900.0, 170.0, 104.0, 6).visible, 6);
    }
}
