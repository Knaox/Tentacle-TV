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
mod data;
pub mod detail;
mod detail_parts;
mod parts;
mod tiles;

use gpui::{
    AnyElement, App, AppContext, Context, Div, Entity, IntoElement, Render, SharedString, Subscription, Window, div,
    prelude::*, px,
};
use tentacle_client::{Event, OfflineEvent};
use tentacle_gpui_kit::engine::{self, Loadable, Resource};
use tentacle_gpui_kit::motion::billboard::{HeroStage, frame_size as stage_frame, section as stage_section};
use tentacle_gpui_kit::{connectivity, i18n, page, route, session, t, theme};

use data::Catalog;
use parts::{empty, grid_of, section};
use tentacle_gpui_kit::theme::TextScaleExt;
use tiles::Tile;

pub const ROUTE: &str = "/on-device";

pub fn init(cx: &mut App) {
    route::register(cx, ROUTE, |_, _, _, cx| cx.new(CatalogPage::new).into());
    detail::init(cx);
}

pub struct CatalogPage {
    catalog: Resource<Catalog>,
    /// Le décor de la bannière (celui de l'accueil en ligne) et le titre qu'il montre.
    stage: Entity<HeroStage>,
    staged: Option<String>,
    scroll: gpui::ScrollHandle,
    hovered: Option<SharedString>,
    _events: Subscription,
    _connectivity: Subscription,
    _stage: Subscription,
}

impl CatalogPage {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let stage = cx.new(HeroStage::new);
        Self {
            catalog: Resource::load(cx, |page| &mut page.catalog, data::load),
            _stage: cx.observe(&stage, |_, _, cx| cx.notify()),
            stage,
            staged: None,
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

    /// La bannière dans le décor du kit (`motion::billboard`) ; un autre titre y passe en fondu enchaîné.
    fn hero(&mut self, hero: &billboard::Hero, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        if self.staged.as_deref() != Some(hero.entry.item_id.as_str()) {
            self.staged = Some(hero.entry.item_id.clone());
            let slide = billboard::slide(hero);
            self.stage.update(cx, |stage, cx| stage.show(slide, cx));
        }
        let frame = stage_frame(window);
        stage_section(self.stage.read(cx), frame, vec![billboard::content(hero)], window).into_any_element()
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
        let mut body = div().flex().flex_col().gap(px(40.0));
        let mut hero = None;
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
        if profile {
            // `ProfileOfflineScreen` : rien n'est gardé pour un profil.
            body = body.child(parts::profile_empty());
        } else if let Loadable::Ready(catalog) = self.catalog.state() {
            let catalog = catalog.clone();
            if catalog.complete == 0 {
                body = body.child(empty(offline));
            } else {
                // L'allure de l'accueil (I-9) : la bannière en tête, puis les rangées.
                hero = catalog.hero.as_ref().map(|hero| self.hero(hero, window, cx));
                body = body
                    .children(self.row(i18n::tr("common:resumeWatching"), &catalog.resume, cx))
                    .children(self.row(i18n::tr("common:nextEpisode"), &catalog.next_up, cx))
                    .children(self.grid(&catalog, cx));
            }
        }
        let with_hero = hero.is_some();
        // Le titre (et son Retour, en ligne) : seul sans bannière ; au-dessus d'elle en ligne
        // (`/on-device` du menu du compte) ; hors ligne, le surtitre de la bannière le dit.
        let titled = !profile && (!with_hero || !offline);
        div()
            .id("offline-catalog")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .child(
                div()
                    .w_full()
                    .pt(theme::TOPNAV_HEIGHT + if with_hero && !titled { px(0.0) } else { px(40.0) })
                    .pb(px(96.0))
                    .when(titled, |page| {
                        page.child(
                            div()
                                .px(theme::ROW_GUTTER_DESKTOP)
                                .pb(px(if with_hero { 24.0 } else { 40.0 }))
                                .child(heading),
                        )
                    })
                    .children(hero)
                    .child(div().px(theme::ROW_GUTTER_DESKTOP).child(body)),
            )
    }
}
