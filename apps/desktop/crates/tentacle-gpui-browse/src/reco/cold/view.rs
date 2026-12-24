//! L'ÉCRAN du démarrage à froid — `ColdStart` / `ColdStartCard` : l'en-tête d'accueil (surtitre à la
//! teinte de marque, titre, phrase), la jauge et « Plus tard », la grille d'affiches (2 à 6 colonnes),
//! « Afficher d'autres titres », et la pilule de bascule une fois le compte atteint.
use gpui::{AnyElement, Context, Div, SharedString, Window, div, prelude::*, px, size};
use tentacle_client::{ColdStartCard, RecoPageView};
use tentacle_gpui_kit::components::title;
use tentacle_gpui_kit::engine::Loadable;
use tentacle_gpui_kit::images::ImageBox;
use tentacle_gpui_kit::theme::{self, TitleSize, WEIGHT_650, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, bench, components, i18n, icon, page, route, t};

use super::{PAGE_SIZE, TARGET};
use crate::reco::RecoPage;

const GAP_X: f32 = 16.0;

/// La plus petite affiche de la grille.
const NARROWEST: f32 = 150.0;

/// `(colonnes, largeur d'une affiche)` dans cette largeur utile. PUR.
fn columns(room: f32) -> (usize, f32) {
    let count = (((room + GAP_X) / (NARROWEST + GAP_X)).floor() as usize).max(2);
    (count, (room - GAP_X * (count as f32 - 1.0)) / count as f32)
}

fn card(page: &RecoPage, card: &ColdStartCard, width: f32, cx: &mut Context<RecoPage>) -> AnyElement {
    let p = theme::palette();
    let liked = page.cold.liked(card);
    let height = width * 1.5;
    let id = SharedString::from(format!("reco.cold.{}", card.title.jellyfin_item_id));
    let title = card.title.clone();
    let poster = div()
        .relative()
        .w(px(width))
        .h(px(height))
        .rounded(theme::RADIUS_XL)
        .overflow_hidden()
        .when(liked, |poster| poster.border_2().border_color(p.accent))
        .when(!liked, |poster| poster.border_1().border_color(p.border_subtle))
        .child(
            ImageBox::new(id.clone(), card.poster_url.clone())
                .display_size(size(px(width), px(height)))
                .rounded(theme::RADIUS_XL),
        )
        .when(liked, |poster| {
            poster
                .child(div().absolute().inset_0().bg(gpui::linear_gradient(
                    0.0,
                    gpui::linear_color_stop(theme::hex_alpha(0x000000, 0.7), 0.0),
                    gpui::linear_color_stop(theme::hex_alpha(0x000000, 0.0), 0.9),
                )))
                .child(
                    div()
                        .absolute()
                        .top(px(8.0))
                        .right(px(8.0))
                        .size(px(28.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(theme::RADIUS_PILL)
                        .bg(theme::cta_brand_gradient())
                        .child(icon(Icon::CheckBold, px(15.0), p.cta_brand_fg)),
                )
        });
    div()
        .id(id.clone())
        .relative()
        .children(bench::probe(id))
        .w(px(width))
        .cursor_pointer()
        .on_click(cx.listener(move |page, _, _, cx| page.toggle_cold(title.clone(), !liked, cx)))
        .child(poster)
        .child(
            div()
                .mt(px(8.0))
                .truncate()
                .text_size(px(14.0))
                .font_weight(WEIGHT_MEDIUM)
                .text_color(p.text_primary)
                .child(card.title.name.clone()),
        )
        .child(
            div()
                .text_size(px(12.0))
                .text_color(p.text_tertiary)
                .child(card.title.year.map(|year| year.to_string()).unwrap_or_default()),
        )
        .into_any_element()
}

fn header(progress: u32, room: f32) -> Div {
    let p = theme::palette();
    let shown = progress.min(TARGET);
    div()
        .child(
            div()
                .mb(px(10.0))
                .text_size(px(17.0))
                .line_height(px(26.0))
                .font_weight(WEIGHT_650)
                .text_color(p.accent)
                .child(i18n::tr("reco:coldKicker")),
        )
        .child(
            title(i18n::tr("reco:coldTitle"), TitleSize::D1)
                .max_width(px(room))
                .lines(2)
                .color(p.text_primary),
        )
        .child(
            div()
                .mt(px(14.0))
                .max_w(px(620.0))
                .text_size(px(16.5))
                .line_height(px(25.0))
                .text_color(p.text_secondary)
                .child(i18n::tr("reco:coldBody")),
        )
        .child(
            div()
                .mt(px(26.0))
                .flex()
                .items_center()
                .gap(px(16.0))
                .child(
                    div()
                        .w(px(220.0))
                        .h(px(8.0))
                        .rounded(theme::RADIUS_PILL)
                        .bg(p.gauge_track)
                        .child(
                            div()
                                .h_full()
                                .w(gpui::relative(shown as f32 / TARGET as f32))
                                .rounded(theme::RADIUS_PILL)
                                .bg(p.accent),
                        ),
                )
                .child(
                    div()
                        .text_size(px(15.0))
                        .font_weight(WEIGHT_650)
                        .text_color(p.text_primary)
                        .child(t!("reco:coldProgress", count = shown)),
                )
                .child(
                    div().ml_auto().child(
                        components::Button::new("reco.cold.later", i18n::tr("reco:coldLater"))
                            .variant(components::ButtonVariant::Ghost)
                            .on_click(|_, _, cx| route::navigate("/", cx)),
                    ),
                ),
        )
}

/// La pilule de bascule, qui flotte au bas de la fenêtre dès que le compte y est.
pub(super) fn ready_pill(cx: &mut Context<RecoPage>) -> Div {
    let p = theme::palette();
    div()
        .absolute()
        .left_0()
        .right_0()
        .bottom(px(24.0))
        .flex()
        .justify_center()
        .child(
            div()
                .id("reco.cold.ready")
                .occlude()
                .flex()
                .items_center()
                .gap(px(16.0))
                .py(px(10.0))
                .pl(px(20.0))
                .pr(px(10.0))
                .rounded(theme::RADIUS_PILL)
                .border_1()
                .border_color(p.border_subtle)
                .bg(p.surface_modal)
                .shadow(theme::box_shadow(theme::shadows().shadow_edge))
                .child(
                    div()
                        .text_size(px(14.0))
                        .text_color(p.text_secondary)
                        .child(i18n::tr("reco:coldReadyHint")),
                )
                .child(
                    div()
                        .id("reco.cold.cta")
                        .children(bench::probe("reco.cold.cta"))
                        .px(px(20.0))
                        .py(px(8.0))
                        .rounded(theme::RADIUS_PILL)
                        .bg(theme::cta_brand_gradient())
                        .text_size(px(14.0))
                        .font_weight(WEIGHT_SEMIBOLD)
                        .text_color(p.cta_brand_fg)
                        .cursor_pointer()
                        .on_click(cx.listener(|page, _, _, cx| page.finish_cold(cx)))
                        .child(i18n::tr("reco:coldCta")),
                ),
        )
}

/// L'écran entier (la pilule est posée par la page, par-dessus son défilement).
pub(super) fn screen(cold: &RecoPage, view: &RecoPageView, window: &Window, cx: &mut Context<RecoPage>) -> AnyElement {
    let room = f32::from(page::width(window) - page::PAD_LEFT - page::PAD_RIGHT);
    let (_, width) = columns(room);
    let progress = cold.cold.progress(view.signal_count);
    let grid: AnyElement =
        match cold.cold.grid.state() {
            Loadable::Loading => div()
                .flex()
                .flex_wrap()
                .gap_x(px(GAP_X))
                .gap_y(px(32.0))
                .children((0..12usize).map(|index| {
                    components::skeleton(("reco-cold", index), px(width), px(width * 1.5), theme::RADIUS_XL)
                }))
                .into_any_element(),
            Loadable::Failed(refused) => {
                components::error_state(i18n::tr("common:contentErrorTitle"), refused).into_any_element()
            }
            Loadable::Ready(cards) => {
                let shown: Vec<AnyElement> = cards
                    .iter()
                    .take(cold.cold.visible)
                    .map(|one| card(cold, one, width, cx))
                    .collect();
                let more = cards.len() > cold.cold.visible;
                div()
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_x(px(GAP_X))
                            .gap_y(px(32.0))
                            .children(shown),
                    )
                    .when(more, |grid| {
                        grid.child(
                            div().mt(px(40.0)).flex().justify_center().child(
                                components::Button::new("reco.cold.more", i18n::tr("reco:coldMore"))
                                    .variant(components::ButtonVariant::Ghost)
                                    .on_click(cx.listener(|page, _, _, cx| {
                                        page.cold.visible += PAGE_SIZE;
                                        cx.notify();
                                    })),
                            ),
                        )
                    })
                    .into_any_element()
            }
        };
    super::super::body::no_scene(cx);
    super::super::body::framed(None)
        .min_h(page::height(window))
        .pb(px(120.0))
        .child(
            div()
                .mt(px(34.0))
                .pl(page::PAD_LEFT)
                .pr(page::PAD_RIGHT)
                .child(header(progress, room))
                .child(div().mt(px(34.0)).child(grid)),
        )
        .into_any_element()
}
