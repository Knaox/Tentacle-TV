//! « SUR CET APPAREIL » — `OfflineCatalog.tsx` de la référence : le catalogue des titres gardés,
//! l'accueil du MODE HORS LIGNE (la garde de la coquille y mène depuis `/`) et `/on-device` en
//! ligne (avec un Retour). Une session de PROFIL n'a rien de gardé à elle : hors ligne, une phrase
//! le dit (`ProfileOfflineScreen`) ; en ligne, la garde la ramène à l'accueil.
//!
//! ÉCARTS (non faits ici) : la bannière locale (`OfflineBillboard`), la recherche et les puces de
//! bibliothèque (`OfflineLibrarySection`), la musique gardée (`OfflineMusicEntry`, zone `octave`).
mod data;
pub mod detail;
mod detail_parts;
mod parts;
mod tiles;

use gpui::{
    AnyElement, App, AppContext, Context, Div, IntoElement, Render, SharedString, Subscription, Window, div,
    prelude::*, px,
};
use tentacle_client::{Event, OfflineEvent};
use tentacle_gpui_kit::engine::{self, Loadable, Resource};
use tentacle_gpui_kit::{connectivity, i18n, page, route, session, t, theme};

use data::Catalog;
use parts::{empty, grid_of, section, urlencode};
use tentacle_gpui_kit::theme::TextScaleExt;
use tiles::Tile;

pub const ROUTE: &str = "/on-device";

pub fn init(cx: &mut App) {
    route::register(cx, ROUTE, |_, _, _, cx| cx.new(CatalogPage::new).into());
    detail::init(cx);
}

pub struct CatalogPage {
    catalog: Resource<Catalog>,
    scroll: gpui::ScrollHandle,
    hovered: Option<SharedString>,
    _events: Subscription,
    _connectivity: Subscription,
}

impl CatalogPage {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            catalog: Resource::load(cx, |page| &mut page.catalog, data::load),
            scroll: page::scroll(cx),
            hovered: None,
            _events: engine::on_event(cx, |page, event, cx| {
                if matches!(event, Event::Offline(OfflineEvent::Changed)) {
                    page.catalog.reload(cx, |page| &mut page.catalog, data::load);
                }
            }),
            // En ligne, le Retour paraît ; hors ligne, il part.
            _connectivity: connectivity::observe(cx, |_, cx| cx.notify()),
        }
    }

    fn hover_handler(
        &self,
        key: SharedString,
        cx: &mut Context<Self>,
    ) -> impl Fn(bool, &mut Window, &mut App) + 'static {
        let me = cx.weak_entity();
        move |hovered, _, cx| {
            let key = key.clone();
            me.update(cx, |page, cx| {
                if hovered {
                    page.hovered = Some(key);
                } else if page.hovered.as_ref() == Some(&key) {
                    page.hovered = None;
                }
                cx.notify();
            })
            .ok();
        }
    }

    fn tile(&self, tile: Tile, width: f32, ratio: f32, target: String, cx: &mut Context<Self>) -> AnyElement {
        let hovered = self.hovered.as_ref() == Some(&tile.key);
        let on_hover = self.hover_handler(tile.key.clone(), cx);
        tiles::tile(
            tile,
            width,
            ratio,
            hovered,
            on_hover,
            Box::new(move |_, _, cx| route::navigate(target.as_str(), cx)),
        )
        .into_any_element()
    }

    /// « Reprendre », « Épisode suivant » : des vignettes 16:9 (`w-[19rem]`) ; le clic les lit.
    fn row(
        &self,
        title: String,
        entries: &[tentacle_client::OfflineCatalogEntry],
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        if entries.is_empty() {
            return None;
        }
        let cards: Vec<AnyElement> = entries
            .iter()
            .map(|entry| {
                let heading = entry
                    .series_name
                    .clone()
                    .unwrap_or_else(|| entry.title.clone().unwrap_or_default());
                let subtitle = entry.series_name.as_ref().and(entry.title.clone());
                let tile = Tile {
                    key: format!("offline-row-{}", entry.item_id).into(),
                    image: data::still(entry),
                    title: heading,
                    subtitle,
                    progress: data::progress(entry),
                    watched: entry.played,
                };
                self.tile(tile, 304.0, 9.0 / 16.0, format!("/watch/{}", entry.item_id), cx)
            })
            .collect();
        Some(section(title, None, div().flex().gap(px(12.0)).children(cards)))
    }

    fn grid(&self, catalog: &Catalog, cx: &mut Context<Self>) -> Vec<Div> {
        let mut out = Vec::new();
        let width = 168.0;
        if !catalog.movies.is_empty() {
            let cells: Vec<AnyElement> = catalog
                .movies
                .iter()
                .map(|movie| {
                    let tile = Tile {
                        key: format!("offline-movie-{}", movie.item_id).into(),
                        image: data::poster(&movie.item_id),
                        title: movie.title.clone().unwrap_or_default(),
                        subtitle: None,
                        progress: data::progress(movie),
                        watched: movie.played,
                    };
                    self.tile(tile, width, 1.5, format!("/offline/item/{}", movie.item_id), cx)
                })
                .collect();
            let count = Some(catalog.movies.len());
            out.push(section(i18n::tr("downloads:sectionMovies"), count, grid_of(cells)));
        }
        if !catalog.series.is_empty() {
            let cells: Vec<AnyElement> = catalog
                .series
                .iter()
                .map(|group| {
                    let tile = Tile {
                        key: format!("offline-series-{}", group.key).into(),
                        image: data::series_poster(&group.poster_item_id),
                        title: group.series_name.clone(),
                        subtitle: Some(t!("downloads:episodesCount", count = group.episode_count as usize)),
                        progress: None,
                        watched: false,
                    };
                    let target = format!("/offline/series/{}", urlencode(&group.key));
                    self.tile(tile, width, 1.5, target, cx)
                })
                .collect();
            let count = Some(catalog.series.len());
            out.push(section(i18n::tr("downloads:sectionSeries"), count, grid_of(cells)));
        }
        out
    }
}

impl Render for CatalogPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let offline = connectivity::offline(cx);
        let mut body = div().flex().flex_col().gap(px(40.0));
        if session::profile_session(cx).is_some() {
            // `ProfileOfflineScreen` : rien n'est gardé pour un profil.
            body = body.child(
                div()
                    .mt(px(64.0))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(12.0))
                    .text_center()
                    .child(
                        div()
                            .text_scale(theme::HEADING_3)
                            .text_color(p.text_primary)
                            .child(i18n::tr("downloads:offlineEmptyTitle")),
                    )
                    .child(
                        div()
                            .max_w(px(460.0))
                            .text_size(px(14.0))
                            .text_color(p.text_secondary)
                            .child(i18n::tr("profilePicker:session.offlineMessage")),
                    ),
            );
        } else {
            let heading = div()
                .flex()
                .items_center()
                .gap(px(14.0))
                .when(!offline, |row| row.child(crate::pages::parts::back_button()))
                .child(
                    div()
                        .text_scale(theme::DISPLAY_3)
                        .text_color(p.text_primary)
                        .child(i18n::tr("downloads:heroLabel")),
                );
            body = body.child(heading);
            match self.catalog.state() {
                Loadable::Ready(catalog) if catalog.complete == 0 => body = body.child(empty(offline)),
                Loadable::Ready(catalog) => {
                    let catalog = catalog.clone();
                    body = body
                        .children(self.row(i18n::tr("common:resumeWatching"), &catalog.resume, cx))
                        .children(self.row(i18n::tr("common:nextEpisode"), &catalog.next_up, cx))
                        .children(self.grid(&catalog, cx));
                }
                _ => {}
            }
        }
        div()
            .id("offline-catalog")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .child(
                div()
                    .w_full()
                    .px(theme::ROW_GUTTER_DESKTOP)
                    .pt(theme::TOPNAV_HEIGHT + px(40.0))
                    .pb(px(96.0))
                    .child(body),
            )
    }
}
