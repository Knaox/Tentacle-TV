//! La BARRE DE PROGRESSION (`GlassSeekbar`, `.lgp-scrub__*`) : nue sur le voile — un rail de
//! 4 px (6,8 au survol), le tampon, la part lue au dégradé de marque, la poignée blanche de
//! 14 px au survol, et la bulle du temps survolé (`.lgp-trickplay__time`).

use gpui::{
    Div, IntoElement, ParentElement, Pixels, Styled, div, linear_color_stop, linear_gradient, px, relative, size,
};
use tentacle_gpui_kit::images::{ImageBox, Placeholder, image_id};
use tentacle_gpui_kit::motion;
use tentacle_gpui_kit::theme::{self, ShadowLayer, WEIGHT_SEMIBOLD, hex_alpha};

use super::format::format_duration;
use super::tokens::{
    THUMB, TIMELINE_HEIGHT, TRACK_HEIGHT, TRACK_HOVER_SCALE, fg, progress_fill, tabular_nums, time_dim, track,
    track_buffer,
};

pub struct Timeline {
    /// La largeur de la barre, en points.
    pub width: Pixels,
    /// La part lue et la part chargée, de 0 à 1.
    pub progress: f32,
    pub buffered: f32,
    /// Le pointeur est dessus (ou un glisser est en cours) : rail épaissi, poignée visible.
    pub lift: f32,
    /// Le temps survolé : (fraction, secondes).
    pub hover: Option<(f32, f64)>,
    /// La vignette de l'instant survolé, si le titre en a.
    pub frame: Option<TrickFrame>,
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

/// `--lg-player-progress-edge` : `0 0 0 .5px rgb(0 0 0 / .45), 0 1px 3px rgb(0 0 0 / .4)`.
fn rail_edge() -> Vec<gpui::BoxShadow> {
    let layer = |y: f32, blur: f32, spread: f32, alpha: f32| ShadowLayer {
        x: 0.0,
        y,
        blur,
        spread,
        color: hex_alpha(0x000000, alpha),
        inset: false,
    };
    theme::box_shadow(&[layer(0.0, 0.0, 0.5, 0.45), layer(1.0, 3.0, 0.0, 0.4)])
}

/// La zone de la barre (18 px de haut) ; les gestes se posent sur ce qu'elle rend.
pub fn timeline(view: Timeline) -> Div {
    // `scaleY(1.7)` au survol, en 275 ms (ressort « settle »).
    let lift = view.lift.clamp(0.0, 1.2);
    let rail_height = TRACK_HEIGHT * (1.0 + (TRACK_HOVER_SCALE - 1.0) * lift);
    let (from, to) = progress_fill();
    let rail = div()
        .relative()
        .w_full()
        .h(px(rail_height))
        .rounded(theme::RADIUS_PILL)
        .overflow_hidden()
        .bg(track())
        .shadow(rail_edge())
        .child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .left_0()
                .w(relative(view.buffered.clamp(0.0, 1.0)))
                .bg(track_buffer()),
        )
        .child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .left_0()
                .w(relative(view.progress.clamp(0.0, 1.0)))
                .rounded(theme::RADIUS_PILL)
                .bg(linear_gradient(
                    90.0,
                    linear_color_stop(from, 0.0),
                    linear_color_stop(to, 1.0),
                )),
        );
    let mut zone = div()
        .relative()
        .w_full()
        .h(TIMELINE_HEIGHT)
        .flex()
        .items_center()
        .cursor_pointer()
        .child(rail);
    if lift > 0.01 {
        // `scale(0)` → `scale(1)` depuis le centre de la poignée.
        let x = view.width * view.progress.clamp(0.0, 1.0);
        let thumb = THUMB * lift;
        zone = zone.child(
            div()
                .absolute()
                .left(x - px(thumb / 2.0))
                .top((TIMELINE_HEIGHT - px(thumb)) / 2.0)
                .size(px(thumb))
                .rounded(theme::RADIUS_PILL)
                .bg(fg())
                // `--lg-player-thumb-edge` : `0 0 0 .5px rgb(0 0 0 / .35)`.
                .shadow(theme::box_shadow(&[ShadowLayer {
                    x: 0.0,
                    y: 0.0,
                    blur: 0.0,
                    spread: 0.5,
                    color: hex_alpha(0x000000, 0.35),
                    inset: false,
                }])),
        );
    }
    if let Some((fraction, seconds)) = view.hover {
        // `.lgp-trickplay` paraît en fondu (180 ms) en montant de 3 points ; la clé reste la même
        // tant que le pointeur survole : le geste ne se rejoue pas à chaque instant visé.
        let shown = bubble(view.width, fraction, seconds, view.frame);
        zone = zone.child(motion::rise_in("player-trickplay", shown, theme::DURATION_MENU_IN, 3.0));
    }
    zone
}

/// `.lgp-trickplay` : la vignette (si le titre en a) puis le temps survolé, posés juste au-dessus
/// de la zone, centrés sur le pointeur et tenus dans la barre.
fn bubble(width: Pixels, fraction: f32, seconds: f64, frame: Option<TrickFrame>) -> Div {
    // 12 / 600, interligne 20, 8 px de côté : la largeur suit le texte (m:ss ≈ 41 px).
    let label = format_duration(seconds);
    let label_width = 16.0 + 6.2 * label.len() as f32;
    let (bubble_width, lift) = match &frame {
        // La vignette, 6 px, le temps (20 px).
        Some(frame) => (frame.width, frame.height + 6.0 + 20.0),
        None => (label_width, 20.0),
    };
    let half = px(bubble_width / 2.0);
    let center = (width * fraction.clamp(0.0, 1.0)).max(half).min(width - half);
    let time = div()
        .px(px(8.0))
        .rounded(theme::RADIUS_PILL)
        .bg(time_dim())
        .text_color(fg())
        .text_size(px(12.0))
        .line_height(px(20.0))
        .font_weight(WEIGHT_SEMIBOLD)
        .font_features(tabular_nums())
        // Jamais sur deux lignes (« 0:4 » / « 5 ») : la largeur estimée sans vignette est juste.
        .whitespace_nowrap()
        .child(label);
    div()
        .absolute()
        .top(px(-lift))
        .left(center - half)
        .w(px(bubble_width))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(6.0))
        .children(frame.map(trick_frame))
        .child(time)
}

/// La taille de DÉCODAGE d'une case et le nombre de cases d'une planche — la vignette et le
/// préchargement des planches (`stage/trick_sheets.rs`) demandent ainsi la MÊME entrée du cache.
/// La planche se décode ENTIÈRE (la case fois le nombre de cases), à la part de sa taille affichée
/// que dit la case (`TrickFrame::decode`) : à mi-taille sur un écran à l'échelle 2, où une case fait
/// alors 256 px de large — assez pour une vignette, quatre fois moins de mémoire.
pub fn sheet_layout(frame: &TrickFrame) -> (gpui::Size<Pixels>, f32, f32) {
    let cell = size(px(frame.width * frame.decode), px(frame.height * frame.decode));
    let columns = (frame.sheet_width / frame.width).round();
    let rows = (frame.sheet_height / frame.height).round();
    (cell, columns, rows)
}

/// `.lgp-trickplay__frame` : la case de la planche, arrondie à `--lg-player-radius-trickplay`
/// (`--lg-radius-sm`, 12 px), sur son fond d'attente (`--lg-player-placeholder`, `#25222e`) le temps
/// que la planche arrive, comme la référence. La case est peinte par `ImageBox::cell` : l'arrondi
/// porte sur la CASE (fond, image, ombre). Avant (D-21), la planche entière était décalée dans une
/// boîte rognée, que GPUI ne coupe qu'à angles droits : un rectangle sans coins.
fn trick_frame(frame: TrickFrame) -> impl IntoElement {
    let radius = px(theme::glass::LG_RADIUS_SM);
    let (cell, columns, rows) = sheet_layout(&frame);
    div()
        .flex_none()
        .w(px(frame.width))
        .h(px(frame.height))
        .rounded(radius)
        .shadow(rail_edge())
        .child(
            ImageBox::new(image_id(frame.url.clone()), Some(frame.url))
                .display_size(cell)
                .cell(
                    columns,
                    rows,
                    (frame.x / frame.width).round(),
                    (frame.y / frame.height).round(),
                )
                .rounded(radius)
                .placeholder(Placeholder::Color(theme::hex(0x25222E)))
                .eager(),
        )
}
