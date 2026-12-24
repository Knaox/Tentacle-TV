//! L'APERÇU au survol de la barre (`.peek`) : la scène de l'instant visé, son temps et son chapitre écrits dessus. Il
//! suit le pointeur, tenu dans la barre. Sans planche de vignettes : une pastille, le temps et le chapitre seuls.

use gpui::{Div, IntoElement, ParentElement, Pixels, SharedString, Styled, div, px, size};
use tentacle_gpui_kit::images::{ImageBox, Placeholder, image_id};
use tentacle_gpui_kit::motion;
use tentacle_gpui_kit::theme::{self, ShadowLayer, WEIGHT_650, hex, hex_alpha};

use super::format::format_duration;
use super::scrim;
use super::tokens::{TIMELINE_HEIGHT, fg, fg_2, ink_deep, shade, tabular_nums};

/// La largeur de l'aperçu.
pub const WIDTH: f32 = 240.0;
const RADIUS: Pixels = px(12.0);
/// Le pied de l'aperçu, au-dessus de la zone de la barre.
const ABOVE: Pixels = px(4.0);
/// Le voile sous le temps, au pied de la scène.
const VEIL: Pixels = px(64.0);

/// L'instant visé.
#[derive(Clone, Debug, PartialEq)]
pub struct Peek {
    pub fraction: f32,
    pub seconds: f64,
    pub chapter: Option<SharedString>,
}

/// Une case d'une planche de vignettes (`PlaybackTrickplayFrame`) : l'adresse de la planche, la
/// place de la case dedans, les tailles AFFICHÉES de la case et de la planche.
#[derive(Clone, Debug, PartialEq)]
pub struct TrickFrame {
    pub url: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub sheet_width: f32,
    pub sheet_height: f32,
    /// La part de sa taille affichée à laquelle la planche se DÉCODE (`stage/trickplay.rs`,
    /// `decode_factor` : 0,5 à l'échelle 2 — le cache décode à la taille affichée × l'échelle).
    pub decode: f32,
}

/// La taille de DÉCODAGE d'une case et le nombre de cases d'une planche — la vignette et le
/// préchargement des planches (`stage/trick_sheets.rs`) demandent ainsi la MÊME entrée du cache.
/// La planche se décode ENTIÈRE (la case fois le nombre de cases), à la part de sa taille affichée
/// que dit la case (`TrickFrame::decode`) : à mi-taille sur un écran à l'échelle 2, où une case fait
/// alors 240 px de large — assez pour une vignette, quatre fois moins de mémoire.
pub fn sheet_layout(frame: &TrickFrame) -> (gpui::Size<Pixels>, f32, f32) {
    let cell = size(px(frame.width * frame.decode), px(frame.height * frame.decode));
    let columns = (frame.sheet_width / frame.width).round();
    let rows = (frame.sheet_height / frame.height).round();
    (cell, columns, rows)
}

/// Le bord gauche de la bulle : centrée sur l'instant visé, jamais hors de la barre. PUR.
fn left_of(bar: Pixels, fraction: f32, width: Pixels) -> Pixels {
    let half = width / 2.0;
    (bar * fraction.clamp(0.0, 1.0)).max(half).min((bar - half).max(half)) - half
}

/// L'aperçu ; il paraît en montant de 4 points, une fois : la clé reste la même tant que le pointeur
/// survole, le geste ne se rejoue pas à chaque instant visé.
pub fn peek(bar: Pixels, view: Peek, frame: Option<TrickFrame>) -> impl IntoElement {
    let time = format_duration(view.seconds);
    let width = match (&frame, &view.chapter) {
        (Some(frame), _) => frame.width,
        // Sans vignette, la pastille se serre sur ses mots (13 points : environ 7 par signe).
        (None, chapter) => {
            let signs = time.len() + chapter.as_ref().map_or(0, |name| name.chars().count() + 2);
            (26.0 + 7.4 * signs as f32).clamp(64.0, WIDTH)
        }
    };
    let words = div()
        .w_full()
        .px(px(12.0))
        .flex()
        .items_baseline()
        .gap(px(8.0))
        .line_height(px(20.0))
        .font_weight(WEIGHT_650)
        .font_features(tabular_nums())
        .whitespace_nowrap()
        .text_size(px(13.0))
        .child(div().flex_none().text_size(px(15.0)).text_color(fg()).child(time))
        .children(
            view.chapter
                .map(|name| div().min_w_0().truncate().text_color(fg_2()).child(name)),
        );
    let shadow = theme::box_shadow(&[ShadowLayer {
        x: 0.0,
        y: 12.0,
        blur: 32.0,
        spread: -10.0,
        color: hex_alpha(0x000000, 0.7),
        inset: false,
    }]);
    let place = div()
        .absolute()
        .bottom(TIMELINE_HEIGHT + ABOVE)
        .left(left_of(bar, view.fraction, px(width)))
        .w(px(width))
        .shadow(shadow);
    let bubble = match frame {
        Some(frame) => place.rounded(RADIUS).child(scene(frame, words)),
        None => place
            .h(px(32.0))
            .rounded(theme::RADIUS_PILL)
            .bg(ink_deep())
            .flex()
            .items_center()
            .child(words.justify_center()),
    };
    motion::rise_in("player-peek", bubble, theme::DURATION_MENU_IN, 4.0)
}

/// La case de la planche, ses mots au pied, un filet clair autour : elle se détache d'une image sombre comme d'une claire.
fn scene(frame: TrickFrame, words: Div) -> Div {
    let (cell, columns, rows) = sheet_layout(&frame);
    div()
        .relative()
        .w(px(frame.width))
        .h(px(frame.height))
        .rounded(RADIUS)
        .bg(hex(0x1B1B1D))
        .child(
            ImageBox::new(image_id(frame.url.clone()), Some(frame.url))
                .display_size(cell)
                .cell(
                    columns,
                    rows,
                    (frame.x / frame.width).round(),
                    (frame.y / frame.height).round(),
                )
                .rounded(RADIUS)
                .placeholder(Placeholder::None)
                .eager(),
        )
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom_0()
                .h(VEIL.min(px(frame.height)))
                .rounded_b(RADIUS)
                .bg(scrim::vertical(shade(0.0), shade(0.82))),
        )
        .child(div().absolute().left_0().right_0().bottom(px(8.0)).child(words))
        .child(
            div()
                .absolute()
                .inset_0()
                .rounded(RADIUS)
                .border_1()
                .border_color(hex_alpha(0xFFFFFF, 0.18)),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bubble_stays_inside_the_bar() {
        let (bar, width) = (px(1000.0), px(240.0));
        assert_eq!(left_of(bar, 0.5, width), px(380.0));
        assert_eq!(left_of(bar, 0.0, width), px(0.0));
        assert_eq!(left_of(bar, 1.0, width), px(760.0));
        // Une barre plus étroite que la bulle : elle part du bord, sans paniquer.
        assert_eq!(left_of(px(100.0), 0.9, width), px(0.0));
    }
}
