//! « SUR CET APPAREIL » — `OfflineCatalog.tsx` de la référence : le catalogue des titres gardés,
//! l'accueil du MODE HORS LIGNE (la garde de la coquille y mène depuis `/`) et `/on-device` en
//! ligne (avec un Retour). Une session de PROFIL n'a rien de gardé à elle : hors ligne, une phrase
//! le dit (`ProfileOfflineScreen`) ; en ligne, la garde la ramène à l'accueil.
//!
//! Les films et séries ouvrent la FICHE en ligne (`/media/…`), que le moteur sert hors ligne depuis ce
//! qui est gardé (I-9) ; la bannière locale (`OfflineBillboard`) est en tête.
//! ÉCARTS (non faits ici) : la recherche et les puces de
//! bibliothèque (`OfflineLibrarySection`), la musique gardée (`OfflineMusicEntry`, zone `octave`).
mod billboard;
pub(crate) mod data;
pub mod detail;
mod detail_parts;
mod parts;
pub(crate) mod scene;
mod tiles;

use gpui::{
    AnyElement, App, AppContext, Context, Div, IntoElement, Render, SharedString, Subscription, Window, div,
    prelude::*, px,
};
use tentacle_client::{Event, OfflineEvent};
use tentacle_gpui_kit::components::{TitleSize, server_silent, title};
use tentacle_gpui_kit::engine::{self, Loadable, Resource};
use tentacle_gpui_kit::theme::{self, film};
use tentacle_gpui_kit::{comeback, connectivity, i18n, page, route, session, t};

use data::Catalog;
use parts::{empty, grid_of, section};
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
        page::claim_dark_scene(cx); // l'image de la scène passe sous la colonne, et reste sombre en clair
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
        // L'affiche quittée se reconnaît à l'adresse où elle mène (celle de la série, pas de son image).
        let left = target.rsplit('/').next().unwrap_or_default();
        let halo = comeback::halo(left, theme::RADIUS_LG, cx).map(IntoElement::into_any_element);
        tiles::tile(
            tile,
            width,
            ratio,
            hovered,
            on_hover,
            Box::new(move |_, _, cx| route::navigate(target.as_str(), cx)),
            halo,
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
                // Un épisode : « S2 · É5 — titre » (M-14), comme la bannière et la page des titres gardés.
                let subtitle = entry.series_name.as_ref().and(entry.title.clone()).map(|title| {
                    match (entry.parent_index_number, entry.index_number) {
                        (Some(season), Some(episode)) => {
                            t!(
                                "downloads:episodeLine",
                                season = season,
                                episode = episode,
                                title = title
                            )
                        }
                        _ => title,
                    }
                });
                let tile = Tile {
                    key: format!("offline-row-{}", entry.item_id).into(),
                    item_id: entry.item_id.clone(),
                    image: data::still(entry),
                    title: heading,
                    subtitle,
                    progress: data::progress(entry),
                    watched: entry.played,
                };
                self.tile(tile, 304.0, 9.0 / 16.0, format!("/watch/{}", entry.item_id), cx)
            })
            .collect();
        Some(section(
            title,
            None,
            div().flex().flex_wrap().gap(px(14.0)).children(cards),
        ))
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
                        item_id: movie.item_id.clone(),
                        image: data::poster(&movie.item_id),
                        title: movie.title.clone().unwrap_or_default(),
                        subtitle: None,
                        progress: data::progress(movie),
                        watched: movie.played,
                    };
                    self.tile(tile, width, 1.5, data::detail_route(movie), cx)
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
                        item_id: group.poster_item_id.clone(),
                        image: data::series_poster(&group.poster_item_id),
                        title: group.series_name.clone(),
                        subtitle: Some(t!("downloads:episodesCount", count = group.episode_count as usize)),
                        progress: None,
                        watched: false,
                    };
                    self.tile(tile, width, 1.5, data::series_route(group), cx)
                })
                .collect();
            let count = Some(catalog.series.len());
            out.push(section(i18n::tr("downloads:sectionSeries"), count, grid_of(cells)));
        }
        out
    }
}

impl Render for CatalogPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let offline = connectivity::offline(cx);
        let profile = session::profile_session(cx).is_some();
        let page = div()
            .id("offline-catalog")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll);
        // Une panne SUBIE et rien de gardé : la page n'a que la panne à dire, bord à bord. Hors ligne
        // choisi, elle dit comment garder un titre.
        let bare = matches!(self.catalog.state(), Loadable::Ready(catalog) if catalog.complete == 0);
        if bare && !profile && connectivity::auto_episode(cx).is_some() {
            let left = page::bleed() + page::PAD_LEFT;
            return page.child(div().size_full().pl(left).child(server_silent(window, cx)));
        }
        let mut body = div().flex().flex_col().gap(px(56.0));
        let mut hero = None;
        if profile {
            // `ProfileOfflineScreen` : rien n'est gardé pour un profil.
            body = body.child(parts::profile_empty());
        } else if let Loadable::Ready(catalog) = self.catalog.state() {
            let catalog = catalog.clone();
            if catalog.complete == 0 {
                // Le serveur revenu, les couleurs du large s'en vont avec la panne.
                if page::speaks() {
                    film::clear(cx);
                }
                body = body.child(empty(offline));
            } else {
                hero = catalog.hero.as_ref().map(|hero| {
                    film::show(hero.backdrop.as_deref(), cx);
                    scene::scene(
                        &hero.entry.item_id,
                        hero.backdrop.clone(),
                        || billboard::content(hero, window),
                        window,
                        cx,
                    )
                });
                body = body
                    .children(self.row(i18n::tr("common:resumeWatching"), &catalog.resume, cx))
                    .children(self.row(i18n::tr("common:nextEpisode"), &catalog.next_up, cx))
                    .children(self.grid(&catalog, cx));
            }
        }
        // Sans scène, la page dit son nom ; avec elle, son surtitre le dit.
        let heading = (hero.is_none() && !profile).then(|| {
            div()
                .text_color(p.text_primary)
                .child(title(i18n::tr("downloads:heroLabel"), TitleSize::D1).max_width(px(scene::room(window))))
        });
        let top = if hero.is_some() { px(56.0) } else { page::TOP };
        page.children(hero).child(scene::framed(
            div()
                .pt(top)
                .pb(px(110.0))
                .flex()
                .flex_col()
                .gap(px(40.0))
                .children(heading)
                .child(body),
        ))
    }
}
