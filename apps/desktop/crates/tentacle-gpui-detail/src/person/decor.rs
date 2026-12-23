//! LE DÉCOR de l'en-tête d'une personne : son voile (rastérisé), le Retour du socle, et l'attente à
//! la forme de la page.
use std::sync::Arc;

use gpui::{App, Div, RenderImage, Stateful, Window, div, prelude::*, px};
use tentacle_gpui_kit::components::skeleton;
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{Icon, bench, i18n, icon, route};

use crate::paint::gradient::{At, Layer, Shape, stop};
use crate::paint::scrim::{ScrimCache, ScrimKey};

/// `h-[52vh] min-h-[320px]` : la boîte du décor.
pub fn decor_height(window: &Window) -> f32 {
    (f32::from(window.viewport_size().height) * 0.52).max(320.0)
}

/// Le voile du décor (`PersonHero.tsx`) : un fondu vertical vers la page (du bas : plein, 82 % à
/// 38 %, 30 % à 75 %, 55 % en haut) et une assise à gauche (70 % → rien à 60 %), à la couleur de
/// la page — refait quand la fenêtre ou le thème changent.
pub fn veil_image(cache: &mut ScrimCache, window: &mut Window, cx: &mut App) -> Option<Arc<RenderImage>> {
    let width = f32::from(tentacle_gpui_kit::page::width(window));
    let height = decor_height(window);
    let page = theme::palette().surface_0;
    let ink = move |alpha: f32| [page.r, page.g, page.b, alpha];
    let key = ScrimKey {
        width: width.round() as u32,
        height: height.round() as u32,
        tag: u32::from(theme::mode() == theme::ThemeMode::Light),
    };
    cache.get(
        key,
        || {
            let layer = |angle_deg: f32, stops| Layer {
                shape: Shape::Linear { angle_deg },
                stops,
                x: 0.0,
                y: 0.0,
                width,
                height,
            };
            vec![
                layer(
                    0.0,
                    vec![
                        stop(ink(1.0), At::Part(0.0)),
                        stop(ink(0.82), At::Part(0.38)),
                        stop(ink(0.3), At::Part(0.75)),
                        stop(ink(0.55), At::Part(1.0)),
                    ],
                ),
                layer(90.0, vec![stop(ink(0.7), At::Part(0.0)), stop(ink(0.0), At::Part(0.6))]),
            ]
        },
        window,
        cx,
    )
}

/// Le Retour du socle (`BackButton` : `.btn.btn-soft.pl-3.5`, `left-12 top-6`).
pub fn back_button() -> Stateful<Div> {
    let p = theme::palette();
    div()
        .id("person.back")
        .children(bench::probe("person.back"))
        .absolute()
        .left(px(48.0))
        .top(px(24.0))
        .flex()
        .items_center()
        .gap(px(8.0))
        .h(px(40.0))
        .pl(px(14.0))
        .pr(px(18.0))
        .rounded(theme::RADIUS_PILL)
        .bg(p.fill_soft)
        .text_size(px(14.0))
        .line_height(px(14.0))
        .font_weight(theme::WEIGHT_SEMIBOLD)
        .text_color(p.text_primary)
        .cursor_pointer()
        .hover(|style| style.bg(p.fill_strong))
        .child(icon(Icon::ArrowLeft, px(18.0), p.text_primary))
        .child(i18n::tr("common:back"))
        // La coquille porte le retour : celui-ci ne reste que sans historique.
        .when(tentacle_gpui_kit::comeback::button_shown(), |back| back.hidden())
        .on_click(|_, _, cx| {
            if !route::back(cx) {
                route::replace("/", cx);
            }
        })
}

/// L'attente : l'en-tête à la forme de la page (`HeroSkeleton`).
pub fn skeleton_hero(window: &Window) -> Div {
    div()
        .flex()
        .items_end()
        .gap(px(32.0))
        .px(px(48.0))
        .pt(px(f32::from(window.viewport_size().height) * 0.22))
        .child(skeleton("person-skeleton-portrait", px(224.0), px(336.0), px(16.0)))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(12.0))
                .pb(px(4.0))
                .child(skeleton(
                    "person-skeleton-kicker",
                    px(160.0),
                    px(12.0),
                    theme::RADIUS_SM,
                ))
                .child(skeleton("person-skeleton-name", px(448.0), px(40.0), theme::RADIUS_MD))
                .child(skeleton("person-skeleton-count", px(224.0), px(12.0), theme::RADIUS_SM)),
        )
}
