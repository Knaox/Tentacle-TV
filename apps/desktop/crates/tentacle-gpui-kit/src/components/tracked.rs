//! Une ligne de texte à INTERLETTRAGE (`letter-spacing` du CSS) : GPUI n'en a pas. La ligne est
//! mise en forme par le système de texte (crénage gardé), puis chaque glyphe est peint décalé de
//! `rang × interlettrage` — comme le fait le navigateur. Une seule ligne, jamais coupée.
//!
//! Venu de `tentacle-gpui-accounts` (29/11) : le besoin est commun (titres de groupe des rails,
//! surtitres en capitales) — toute l'app le prend ici.
use crate::theme::{self, TextScale};
use gpui::{AnyElement, IntoElement, Rgba, SharedString, Styled, TextRun, Window, canvas, font, point, px};

/// `text` à l'échelle `scale` (taille, interligne, graisse, famille, interlettrage en em).
pub fn tracked_line(text: impl Into<SharedString>, scale: TextScale, color: Rgba, window: &mut Window) -> AnyElement {
    tracked(text.into(), scale, scale.size * scale.tracking_em, color, window)
}

/// Un titre : sur UNE ligne avec son interlettrage s'il tient dans `max`, sinon un texte ordinaire
/// qui passe à la ligne (sans interlettrage : GPUI n'en a pas).
pub fn tracked_title(
    text: impl Into<SharedString>,
    scale: TextScale,
    color: Rgba,
    max: gpui::Pixels,
    window: &mut Window,
) -> AnyElement {
    use crate::theme::TextScaleExt;
    use gpui::ParentElement;
    let text: SharedString = text.into();
    // Largeur approchée sans mise en forme : 0,62 em par caractère suffit à trier court et long.
    if scale.size * (0.62 * text.chars().count() as f32) <= max {
        return tracked_line(text, scale, color, window);
    }
    gpui::div()
        .text_scale(scale)
        .text_color(color)
        .child(text)
        .into_any_element()
}

/// La même, l'interlettrage donné en points (`tracking-wide` d'un libellé : 0,025 em).
pub fn tracked(
    text: SharedString,
    scale: TextScale,
    tracking: gpui::Pixels,
    color: Rgba,
    window: &mut Window,
) -> AnyElement {
    let family = if scale.display {
        theme::FONT_DISPLAY
    } else {
        theme::FONT_TEXT
    };
    let mut face = font(family);
    face.weight = scale.weight.unwrap_or(theme::WEIGHT_NORMAL);
    // Une ligne mise en forme hors des styles n'hérite pas du repli de la racine (emoji sous Linux).
    face.fallbacks = theme::emoji::fallbacks();
    let run = TextRun {
        len: text.len(),
        font: face,
        color: color.into(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let line = window.text_system().shape_line(text.clone(), scale.size, &[run], None);
    // Le CSS ajoute l'interlettrage après CHAQUE caractère, le dernier compris.
    let width = line.width + tracking * text.chars().count() as f32;
    let (size, line_height) = (scale.size, scale.line_height);
    canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            // La ligne de base au milieu de l'interligne, comme une ligne de texte de GPUI.
            let top = (line_height - line.ascent - line.descent) / 2.0;
            let baseline = bounds.origin.y + top + line.ascent;
            for shaped in &line.runs {
                for glyph in &shaped.glyphs {
                    let rank = text[..glyph.index.min(text.len())].chars().count() as f32;
                    let origin = point(
                        bounds.origin.x + glyph.position.x + tracking * rank,
                        baseline + glyph.position.y,
                    );
                    let _ = window.paint_glyph(origin, shaped.font_id, glyph.id, size, color.into());
                }
            }
        },
    )
    .w(width.max(px(0.0)))
    .h(line_height)
    .flex_none()
    .into_any_element()
}
