//! « Filtres » de « Pour vous » (`RecoFiltersMenu.tsx`, REC-11) : un bouton (son compteur quand une
//! plateforme est choisie) qui ouvre un panneau — les FAMILLES de plateformes de la région, logo,
//! multi-sélection, « Toutes les plateformes ». C'est le SERVEUR qui filtre : chaque choix est
//! écrit par le moteur (`toggleRecoPlatform`), puis la page se relit. Sans serveur : aucun bouton.
//!
//! Écart : pas de préchargement de la page au survol d'une plateforme.
use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    Bounds, Context, EventEmitter, IntoElement, Pixels, Render, SharedString, Window, div, img, prelude::*, px,
};
use tentacle_client::{
    Client, DiscoveryAnswer, DiscoveryIntent, DiscoveryRecoAnswer, DiscoveryRecoIntent, RecoFilters, RecoPlatform,
    Refused,
};
use tentacle_gpui_kit::components::menu;
use tentacle_gpui_kit::engine::{self, Resource};
use tentacle_gpui_kit::theme::{self, WEIGHT_BOLD, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, bench, i18n, icon};

use crate::library::bar::anchor::anchored_menu;

async fn read(client: Client) -> Result<RecoFilters, Refused> {
    match client
        .ask(DiscoveryIntent::Reco(DiscoveryRecoIntent::RecoFilters {}))
        .await?
    {
        DiscoveryAnswer::Reco(DiscoveryRecoAnswer::RecoFilters(filters)) => Ok(filters),
        _ => Err(Refused::internal()),
    }
}

async fn toggle(client: Client, id: Option<f64>) -> Result<RecoFilters, Refused> {
    match client
        .ask(DiscoveryIntent::Reco(DiscoveryRecoIntent::ToggleRecoPlatform { id }))
        .await?
    {
        DiscoveryAnswer::Reco(DiscoveryRecoAnswer::ToggleRecoPlatform(filters)) => Ok(filters),
        _ => Err(Refused::internal()),
    }
}

/// Le choix a changé : la page se relit (le serveur sert la page filtrée).
pub struct FiltersChanged;

pub struct RecoFiltersMenu {
    filters: Resource<RecoFilters>,
    open: bool,
    frame: Rc<Cell<Bounds<Pixels>>>,
}

impl EventEmitter<FiltersChanged> for RecoFiltersMenu {}

impl RecoFiltersMenu {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let mut menu = Self {
            filters: Resource::idle(),
            open: false,
            frame: Rc::new(Cell::new(Bounds::default())),
        };
        menu.filters.reload(cx, |menu| &mut menu.filters, read);
        menu
    }

    fn pick(&mut self, id: Option<f64>, cx: &mut Context<Self>) {
        let client = engine::client(cx);
        cx.spawn(async move |menu, cx| {
            let Ok(filters) = toggle(client, id).await else {
                return;
            };
            let _ = menu.update(cx, |menu, cx| {
                menu.filters.set(filters);
                cx.emit(FiltersChanged);
                cx.notify();
            });
        })
        .detach();
    }

    /// Une plateforme du panneau : son logo (ou son initiale), son nom, la coche si choisie.
    fn platform(&self, platform: &RecoPlatform, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let name = SharedString::from(format!("reco.filters.{}", platform.key));
        let id = platform.id;
        let logo = match &platform.logo_url {
            Some(url) => img(SharedString::from(url.clone()))
                .size(px(24.0))
                .rounded(px(6.0))
                .into_any_element(),
            None => div()
                .size(px(24.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(6.0))
                .bg(p.fill_soft)
                .text_size(px(11.0))
                .font_weight(WEIGHT_BOLD)
                .text_color(p.text_secondary)
                .child(platform.label.chars().next().map(String::from).unwrap_or_default())
                .into_any_element(),
        };
        div()
            .id(name.clone())
            .children(bench::probe(name))
            .flex()
            .items_center()
            .gap(px(10.0))
            .px(px(10.0))
            .py(px(8.0))
            .rounded(theme::RADIUS_MD)
            .cursor_pointer()
            .when(platform.active, |row| row.bg(p.accent_soft))
            .when(!platform.active, |row| row.hover(move |style| style.bg(p.fill_soft)))
            .on_click(cx.listener(move |menu, _, _, cx| menu.pick(Some(id), cx)))
            .child(logo)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_size(px(14.0))
                    .text_color(p.text_primary)
                    .child(platform.label.clone()),
            )
            .children(platform.active.then(|| icon(Icon::CheckBold, px(14.0), p.accent)))
    }
}

impl Render for RecoFiltersMenu {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(filters) = self.filters.get().cloned() else {
            return div().into_any_element();
        };
        let p = theme::palette();
        let count = filters.active_count as i64;
        let (rest, ink) = if count > 0 {
            (p.accent_soft, p.accent)
        } else {
            (p.fill_soft, p.text_primary)
        };
        let trigger = div()
            .id("reco.filters")
            .children(bench::probe("reco.filters"))
            .flex()
            .items_center()
            .gap(px(8.0))
            .h(px(40.0))
            .px(px(16.0))
            .rounded(theme::RADIUS_PILL)
            .bg(rest)
            .hover(move |style| style.bg(p.fill_strong))
            .text_size(px(14.0))
            .font_weight(WEIGHT_SEMIBOLD)
            .text_color(ink)
            .cursor_pointer()
            .on_click(cx.listener(|menu, _, _, cx| {
                menu.open = !menu.open;
                cx.notify();
            }))
            .child(icon(Icon::SlidersHorizontal, px(15.0), ink))
            .child(i18n::tr("reco:filtersButton"))
            .children((count > 0).then(|| {
                div()
                    .px(px(6.0))
                    .rounded_full()
                    .bg(p.accent)
                    .text_size(px(11.0))
                    .line_height(px(16.0))
                    .font_weight(WEIGHT_BOLD)
                    .text_color(p.on_accent)
                    .child(count.to_string())
            }));
        let platforms: Vec<_> = filters
            .platforms
            .iter()
            .map(|platform| self.platform(platform, cx).into_any_element())
            .collect();
        let panel = menu()
            .w(px(430.0))
            .p(px(16.0))
            .child(
                div()
                    .mb(px(12.0))
                    .text_size(px(12.0))
                    .font_weight(WEIGHT_SEMIBOLD)
                    .text_color(p.text_quaternary)
                    .child(i18n::tr("reco:filtersPlatformsLabel").to_uppercase()),
            )
            .child(div().grid().grid_cols(2).gap(px(6.0)).children(platforms))
            .child(
                div()
                    .id("reco.filters.all")
                    .mt(px(12.0))
                    .text_size(px(12.0))
                    .font_weight(WEIGHT_MEDIUM)
                    .text_color(p.text_tertiary)
                    .when(count == 0, |all| all.opacity(0.5))
                    .when(count > 0, |all| {
                        all.cursor_pointer()
                            .hover(move |style| style.text_color(p.text_primary))
                            .on_click(cx.listener(|menu, _, _, cx| menu.pick(None, cx)))
                    })
                    .child(i18n::tr("reco:providersAll")),
            );
        let on_close = cx.listener(|menu, _, _, cx| {
            menu.open = false;
            cx.notify();
        });
        div()
            .px(theme::ROW_GUTTER_DESKTOP)
            .mb(px(24.0))
            .flex()
            .justify_end()
            .child(anchored_menu(
                "reco.filters.menu",
                self.open,
                trigger,
                panel,
                on_close,
                self.frame.clone(),
                true,
            ))
            .into_any_element()
    }
}
