//! La BULLE du ruban (`.peek`) : la scène de l'instant visé, puis le temps et le chapitre. Elle suit
//! le pointeur, tenue dans la barre. Sans planche de vignettes : le temps et le chapitre seuls.

use gpui::{Corners, IntoElement, ParentElement, Pixels, SharedString, Styled, div, px, size};
use tentacle_gpui_kit::images::{ImageBox, Placeholder, image_id};
use tentacle_gpui_kit::motion;
use tentacle_gpui_kit::theme::{self, ShadowLayer, WEIGHT_650, hex, hex_alpha};

use super::format::format_duration;
use super::tokens::{TIMELINE_HEIGHT, fg, fg_3, tabular_nums};

/// La largeur de la bulle et de sa vignette.
pub const WIDTH: f32 = 240.0;
const RADIUS: Pixels = px(12.0);
/// Le pied de la bulle, au-dessus de la zone (`bottom: 52px`).
const ABOVE: Pixels = px(10.0);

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

/// La bulle ; elle paraît en montant de 3 points, une fois : la clé reste la même tant que le pointeur
/// survole, le geste ne se rejoue pas à chaque instant visé.
pub fn peek(bar: Pixels, view: Peek, frame: Option<TrickFrame>) -> impl IntoElement {
    let time = format_duration(view.seconds);
    let width = match (&frame, &view.chapter) {
        (Some(frame), _) => frame.width,
        // Sans vignette, la bulle se serre sur ses mots (13 points : environ 7 par signe).
        (None, chapter) => {
            let signs = time.len() + chapter.as_ref().map_or(0, |name| name.chars().count() + 2);
            (24.0 + 7.4 * signs as f32).clamp(64.0, WIDTH)
        }
    };
    let caption = div()
        .w_full()
        .px(px(12.0))
        .py(px(6.0))
        .flex()
        .justify_center()
        .gap(px(8.0))
        .text_size(px(13.0))
        .line_height(px(18.0))
        .font_weight(WEIGHT_650)
        .font_features(tabular_nums())
        .whitespace_nowrap()
        .child(div().flex_none().text_color(fg()).child(time))
        .children(
            view.chapter
                .map(|name| div().min_w_0().truncate().text_color(fg_3()).child(name)),
        );
    let caption = if frame.is_some() {
        caption.justify_start()
    } else {
        caption
    };
    let bubble = div()
        .absolute()
        .bottom(TIMELINE_HEIGHT + ABOVE)
        .left(left_of(bar, view.fraction, px(width)))
        .w(px(width))
        .flex()
        .flex_col()
        .rounded(RADIUS)
        .bg(hex(0x161618))
        .shadow(theme::box_shadow(&[ShadowLayer {
            x: 0.0,
            y: 20.0,
            blur: 40.0,
            spread: -14.0,
            color: hex_alpha(0x000000, 0.8),
            inset: false,
        }]))
        .children(frame.map(scene))
        .child(caption);
    motion::rise_in("player-peek", bubble, theme::DURATION_MENU_IN, 3.0)
}

/// La case de la planche, aux coins hauts de la bulle, sur le noir de la bulle tant qu'elle arrive.
fn scene(frame: TrickFrame) -> impl IntoElement {
    let (cell, columns, rows) = sheet_layout(&frame);
    div().flex_none().w(px(frame.width)).h(px(frame.height)).child(
        ImageBox::new(image_id(frame.url.clone()), Some(frame.url))
            .display_size(cell)
            .cell(
                columns,
                rows,
                (frame.x / frame.width).round(),
                (frame.y / frame.height).round(),
            )
            .corners(Corners {
                top_left: RADIUS,
                top_right: RADIUS,
                ..Corners::default()
            })
            .placeholder(Placeholder::Color(hex(0x232326)))
            .eager(),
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
