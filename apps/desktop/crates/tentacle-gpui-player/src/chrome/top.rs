//! Le HAUT de l'habillage (`GlassTopBar`) : le rond de sortie à l'encre (44 px, la flèche de
//! 24 px) et l'en-tête — le titre (Bricolage 17 / 650) et sa ligne d'épisode (13 px).

use gpui::{App, Div, IntoElement, ParentElement, SharedString, Stateful, Styled, Window, div, px};
use tentacle_gpui_kit::theme::{self, ShadowLayer, WEIGHT_650, hex_alpha};
use tentacle_gpui_kit::{Icon, icon, t};

use super::buttons::{Tone, ink_button};
use super::tokens::{GAP, ORB, fg, fg_2, ink};

/// Le rond de sortie (`.lgp-orb`, variante `ink`) ; le geste se pose sur ce qu'il rend.
pub fn orb(window: &mut Window, cx: &mut App) -> Stateful<Div> {
    ink_button(
        window,
        cx,
        "back",
        ORB,
        icon(Icon::ArrowLeft, px(24.0), fg()),
        Some(t!("player:back").into()),
        Tone::Plain,
    )
    .bg(ink())
    .shadow(lift_shadow())
}

/// `--lg-player-lift-shadow`, l'ombre des formes d'encre :
/// `0 6px 18px rgba(0,0,0,.2), 0 1px 3px rgba(0,0,0,.16)`.
pub fn lift_shadow() -> Vec<gpui::BoxShadow> {
    let layer = |y: f32, blur: f32, alpha: f32| ShadowLayer {
        x: 0.0,
        y,
        blur,
        spread: 0.0,
        color: hex_alpha(0x000000, alpha),
        inset: false,
    };
    theme::box_shadow(&[layer(6.0, 18.0, 0.2), layer(1.0, 3.0, 0.16)])
}

/// `.lgp-heading` : le titre et, s'il y en a une, la ligne d'épisode.
pub fn heading(title: SharedString, subtitle: Option<SharedString>) -> impl IntoElement {
    let mut heading = div().min_w_0().flex().flex_col().gap(px(2.0)).child(
        div()
            .truncate()
            .font_family(theme::FONT_DISPLAY)
            .text_size(px(17.0))
            .line_height(px(20.4))
            .font_weight(WEIGHT_650)
            .text_color(fg())
            .child(title),
    );
    if let Some(subtitle) = subtitle {
        heading = heading.child(
            div()
                .truncate()
                .text_size(px(13.0))
                .line_height(px(16.9))
                .text_color(fg_2())
                .child(subtitle),
        );
    }
    heading
}

/// `.lgp-top__lead` : le rond puis l'en-tête, à 12 px.
pub fn lead() -> Div {
    div().flex().items_center().gap(GAP)
}
