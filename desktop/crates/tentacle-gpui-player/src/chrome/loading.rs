//! L'ÉCRAN DE CHARGEMENT de la référence (`PlayerLoadingScreen.tsx`, puis la couche d'attente de
//! `DesktopPlayerOverlays`) : l'image du titre sur l'encre de la page, un voile noir, le titre et
//! sa ligne d'épisode, la barre indéterminée (un segment ivoire qui glisse), et la sortie — la
//! pilule « Retour » à l'encre des capsules, au coin haut-gauche.
//!
//! Deux temps, comme la référence : AVANT le flux (titre, ligne, barre ; voile noir → 0,7 → 0,35)
//! puis le lecteur sans image (barre seule ; voile 0,85 → 0,45 → 0,3).

use std::time::Duration;

use gpui::{
    Animation, AnimationExt, Div, InteractiveElement, IntoElement, ParentElement, Pixels, SharedString, Size, Stateful,
    Styled, div, prelude::FluentBuilder, px, relative,
};
use tentacle_gpui_kit::images::{ImageBox, Placeholder};
use tentacle_gpui_kit::theme::{self, WEIGHT_BOLD, WEIGHT_SEMIBOLD, hex, hex_alpha};
use tentacle_gpui_kit::{Icon, bench, icon, t};

use super::scrim::vertical;
use super::tokens::{black, fg, ink, ink_solid};

/// `bg-[#0B0B0C]` : l'encre de la page, sous l'image.
const PAGE_INK: u32 = 0x0B0B0C;
/// `LoadingBar` : le segment ivoire (`bg-[#F4F2EE]`) sur un rail `bg-white/10`.
const BAR_IVORY: u32 = 0xF4F2EE;
/// `animate-loading-bar` : `loadingBar 1.15s cubic-bezier(0.4, 0, 0.2, 1) infinite`.
const BAR_PERIOD: Duration = Duration::from_millis(1150);

pub struct Loading {
    pub size: Size<Pixels>,
    pub poster: Option<String>,
    pub title: Option<SharedString>,
    pub subtitle: Option<SharedString>,
    /// Le flux n'est pas encore passé au lecteur : le titre et sa ligne se lisent.
    pub before_stream: bool,
}

/// La couche d'attente, OPAQUE : rien de la vidéo ne paraît dessous.
pub fn loading(view: Loading) -> Div {
    // `from-black via-black/70 to-black/35` (page d'attente) ; `from-black/85 via-black/45
    // to-black/30` (lecteur sans image) — du bas vers le haut.
    let (bottom, middle, top) = if view.before_stream {
        (1.0, 0.7, 0.35)
    } else {
        (0.85, 0.45, 0.3)
    };
    let mut footer = div().absolute().left_0().right_0().bottom_0().px(px(64.0)).pb(px(80.0));
    if view.before_stream {
        if let Some(title) = view.title {
            // `font-display text-4xl font-bold tracking-tight`, `mb-1.5`, `max-w-3xl truncate`.
            footer = footer.child(
                div()
                    .max_w(px(768.0))
                    .mb(px(6.0))
                    .truncate()
                    .font_family(theme::FONT_DISPLAY)
                    .text_size(px(36.0))
                    .line_height(px(40.0))
                    .font_weight(WEIGHT_BOLD)
                    .text_color(fg())
                    .child(title),
            );
        }
        if let Some(subtitle) = view.subtitle {
            // `text-base text-white/70`, `mb-6`.
            footer = footer.child(
                div()
                    .max_w(px(768.0))
                    .mb(px(24.0))
                    .truncate()
                    .text_size(px(16.0))
                    .line_height(px(24.0))
                    .text_color(hex_alpha(0xFFFFFF, 0.7))
                    .child(subtitle),
            );
        } else {
            footer = footer.child(div().mb(px(24.0)));
        }
    }
    div()
        .absolute()
        .inset_0()
        .bg(hex(PAGE_INK))
        .when_some(view.poster, |layer, poster| {
            layer.child(
                div().absolute().inset_0().child(
                    ImageBox::new("player-loading-poster", Some(poster))
                        .display_size(view.size)
                        .placeholder(Placeholder::None)
                        .eager(),
                ),
            )
        })
        .child(
            div()
                .absolute()
                .inset_0()
                .flex()
                .flex_col()
                .child(div().w_full().h(relative(0.5)).bg(vertical(black(top), black(middle))))
                .child(
                    div()
                        .w_full()
                        .h(relative(0.5))
                        .bg(vertical(black(middle), black(bottom))),
                ),
        )
        .child(footer.child(loading_bar()))
}

/// `LoadingBar` : 3 px, le segment (un quart du rail) glisse de −100 % à 400 % de sa largeur.
pub(crate) fn loading_bar() -> impl IntoElement {
    div()
        .relative()
        .w_full()
        .h(px(3.0))
        .overflow_hidden()
        .rounded(theme::RADIUS_PILL)
        .bg(hex_alpha(0xFFFFFF, 0.1))
        .child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .w(relative(0.25))
                .rounded(theme::RADIUS_PILL)
                .bg(hex(BAR_IVORY))
                .with_animation(
                    "player-loading-bar",
                    Animation::new(BAR_PERIOD)
                        .repeat()
                        .with_easing(theme::cubic_bezier(0.4, 0.0, 0.2, 1.0)),
                    |segment, t| segment.left(relative(-0.25 + 1.25 * t)),
                ),
        )
}

/// `LoadingBackButton` : la sortie de l'attente (`md:left-6 md:top-5`, 44 px de haut, l'encre des
/// capsules, « Retour » en 14 / 600). Le geste se pose sur ce qu'elle rend.
pub fn back_pill() -> Stateful<Div> {
    div()
        .id("player-loading-back")
        .absolute()
        .left(px(24.0))
        .top(px(20.0))
        .min_h(px(44.0))
        .flex()
        .items_center()
        .gap(px(8.0))
        .pl(px(16.0))
        .pr(px(20.0))
        .rounded(theme::RADIUS_PILL)
        .bg(ink())
        .hover(|style| style.bg(ink_solid()))
        .cursor_pointer()
        .text_size(px(14.0))
        .line_height(px(20.0))
        .font_weight(WEIGHT_SEMIBOLD)
        .text_color(fg())
        .child(icon(Icon::ArrowLeft, px(18.0), fg()))
        .child(t!("player:back"))
        .children(bench::probe("player.loading-back"))
}
