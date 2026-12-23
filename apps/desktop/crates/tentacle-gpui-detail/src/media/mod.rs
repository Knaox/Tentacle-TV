//! LA FICHE d'un titre (`/media/:itemId`) — `apps/web/src/pages/MediaDetail.tsx` : la scène (décor, affiche, titre
//! ou logo, faits, synopsis, actions) puis les sections. Tout vient du moteur (`library.ficheView`), les gestes aussi.
mod actions;
mod arrival;
mod cast;
mod delete;
mod device;
mod device_remove;
mod episode_actions;
mod episode_list;
mod episodes;
mod extras;
mod extras_online;
mod facts;
mod flight;
mod geometry;
mod gestures;
mod informations;
mod keep;
mod overview;
mod play_ring;
mod poster;
mod rating;
mod reveal;
mod rows;
mod season_keys;
mod seasons;
mod seasons_state;
mod sections;
mod selection;
mod stage;
pub(crate) mod state;
mod strip;
mod strip_dress;
mod tech;
mod title;
mod together;
mod trailer_hint;
mod veils;
mod versions;
mod viewer;

use gpui::{Context, IntoElement, Render, ScrollHandle, Subscription, Window, div, prelude::*};
use tentacle_client::FicheView;
use tentacle_gpui_kit::engine::{Loadable, QueryKey, Resource};
use tentacle_gpui_kit::{page, paint::ambient, paint::glow::GlowCache, session, theme::film};

use crate::ask;
use crate::paint::{art::Art, scrim::ScrimCache};
use arrival::Arrival;
use geometry::Geometry;
pub(crate) use seasons::section_header;

/// Le paramètre d'adresse qui ouvre une série sur une saison (`DETAIL_SEASON_PARAM`).
pub const SEASON_PARAM: &str = "season";
/// La fraîcheur de la fiche (`useMediaItem` : `staleTime` de 30 s).
pub(crate) const FRESH: std::time::Duration = std::time::Duration::from_secs(30);

pub struct MediaPage {
    item_id: String,
    /// La saison que l'adresse demande d'ouvrir (`?season=`).
    pub(crate) open_season: Option<String>,
    view: Resource<FicheView>,
    scroll: ScrollHandle,
    /// La rangée du générique.
    pub(crate) cast: strip::Strip,
    scrim: ScrimCache,
    glow: GlowCache,
    arrival: Arrival,
    /// La porte d'arrivée (`usePageArrivalGate`) : la page quittée tient tant que la fiche n'est pas prête.
    pub(crate) gate: page::ArrivalClaim,
    /// Le visuel de la carte cliquée, en vol vers l'affiche.
    flight: Option<flight::Flight>,
    pub(crate) rows: rows::RowsState,
    pub(crate) actions: gestures::ActionsState,
    pub(crate) together: together::TogetherState,
    /// La carte que la page de départ a remise (`arrival::hand_over`), rendue au lecteur par « Lire ».
    pub(crate) handed: Option<tentacle_client::CardModel>,
    pub(crate) seasons: seasons_state::SeasonsState,
    /// Le synopsis est déplié (« Voir plus »).
    overview_open: bool,
    /// Les sections sous la scène sont montées : à l'arrivée d'une fiche ouverte depuis le haut,
    /// seulement une fois la page quittée partie (leurs images ne retiennent pas l'écran).
    pub(crate) sections_ready: bool,
    /// Ce que l'appareil garde de ce titre (le bouton « garder hors ligne »).
    pub(crate) kept: keep::KeptState,
    /// Le pli « Infos techniques ».
    pub(crate) tech: tech::TechState,
    /// « Voir les images », ouverte.
    pub(crate) viewer: Option<viewer::Viewer>,
    pub(crate) viewer_serial: usize,
    /// « Plus d'actions » : supprimer le titre de la bibliothèque.
    pub(crate) deletion: delete::DeleteState,
    /// L'apparition des sections au défilement (`Reveal`).
    pub(crate) reveals: reveal::Reveals,
    _session: Subscription,
    _capabilities: Subscription,
    _arriving: Subscription,
}

/// Les trois images de la scène, demandées à chaque rendu (elles restent « en service »).
pub(crate) struct StageArt {
    pub backdrop: Art,
    /// Le décor réduit, source de la lueur de raccord.
    pub halo: Art,
    pub poster: Art,
    pub logo: Art,
}

impl StageArt {
    fn fetch(view: &FicheView, window: &mut Window, cx: &mut gpui::App) -> Self {
        Self {
            backdrop: Art::fetch(view.backdrop_url.as_deref(), window, cx),
            halo: Art::fetch(view.halo_url.as_deref(), window, cx),
            poster: Art::fetch(view.poster_url.as_deref(), window, cx),
            // Le logo du TITRE seulement (`detailLogoUrl` : `item.ImageTags.Logo`) : un épisode ou une
            // saison gardent leur nom en texte — le moteur leur prête celui de leur série, pour les cartes.
            logo: Art::fetch(
                view.logo_url
                    .as_deref()
                    .filter(|url| url.contains(&format!("/Items/{}/", view.id))),
                window,
                cx,
            ),
        }
    }

    fn settled(&self) -> bool {
        self.backdrop.settled() && self.poster.settled() && self.logo.settled()
    }
}

impl MediaPage {
    pub fn new(item_id: String, open_season: Option<String>, _: &mut Window, cx: &mut Context<Self>) -> Self {
        let wanted = item_id.clone();
        // L'origine de l'ouverture : la carte cliquée a dit d'où part son visuel.
        let flight = flight::Flight::take(cx, &item_id);
        ambient::set_backdrop(ambient::Backdrop::Ours, cx); // ses lumières, peintes par la coquille
        page::claim_bleed(cx); // son image passe sous la colonne
        // Les textures calculées de la scène (voiles, lueur) quittent l'atlas avec la page.
        cx.on_release(|page, cx| {
            page.scrim.release(cx);
            page.glow.release(cx);
        })
        .detach();
        Self {
            view: Resource::cached(
                cx,
                QueryKey::new("detail.view", &item_id),
                FRESH,
                |page| &mut page.view,
                move |client| ask::fiche_view(client, wanted),
            ),
            scroll: page::scroll(cx),
            cast: Default::default(),
            scrim: ScrimCache::default(),
            glow: GlowCache::default(),
            arrival: Arrival::new(flight.is_some(), cx),
            gate: page::claim_arrival(cx),
            handed: tentacle_gpui_kit::arrival::received(cx, &item_id),
            flight,
            rows: rows::RowsState::default(),
            actions: gestures::ActionsState::default(),
            together: Default::default(),
            seasons: seasons_state::SeasonsState::default(),
            overview_open: false,
            sections_ready: false,
            kept: Default::default(),
            tech: Default::default(),
            viewer: None,
            viewer_serial: 0,
            deletion: Default::default(),
            reveals: reveal::Reveals::new(&item_id),
            _session: session::observe(cx, |page, cx| page.reload(cx)),
            _capabilities: state::follow(cx),
            _arriving: state::refresh_on_notify(cx),
            item_id,
            open_season,
        }
    }

    pub(crate) fn view_key(&self) -> QueryKey {
        QueryKey::new("detail.view", &self.item_id)
    }

    pub(crate) fn reload(&mut self, cx: &mut Context<Self>) {
        let wanted = self.item_id.clone();
        self.view
            .reload(cx, |page| &mut page.view, move |client| ask::fiche_view(client, wanted));
    }

    /// Amène la première section (le contenu d'une collection) en haut de la page, sous une marge
    /// de 32 (`scroll-mt-8`).
    pub(crate) fn scroll_to_sections(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let geometry = Geometry::of(window);
        let top = geometry.stage_min_height + if geometry.light { 20.0 } else { 0.0 } + 24.0 - 32.0;
        self.scroll.set_offset(gpui::point(gpui::px(0.0), gpui::px(-top)));
        cx.notify();
    }

    pub(crate) const SEASONS_STRIP: strip::Field = strip::Field {
        read: |page| &page.seasons.strip,
        write: |page| &mut page.seasons.strip,
    };
    pub(crate) const CAST_STRIP: strip::Field = strip::Field {
        read: |page| &page.cast,
        write: |page| &mut page.cast,
    };

    pub(crate) fn toggle_overview(&mut self, cx: &mut Context<Self>) {
        self.overview_open = !self.overview_open;
        cx.notify();
    }
}

impl Render for MediaPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::text::begin(window);
        let geometry = Geometry::of(window);
        self.seasons.strip.tick(window);
        self.cast.tick(window);
        self.rows.extras.strip.tick(window);
        self.reveals.begin(window);
        if self.tech.turning() {
            window.request_animation_frame();
        }
        let body = match self.view.state() {
            Loadable::Loading => stage::placeholder(&geometry, None).into_any_element(),
            Loadable::Failed(refused) => {
                let refused = refused.clone();
                // L'échec se montre tout de suite (`isError && !item`).
                self.report_arrival(false, false, cx);
                stage::failed(&geometry, &refused, window, cx).into_any_element()
            }
            Loadable::Ready(view) => {
                let view = view.clone();
                self.ensure_actions(&view, cx);
                self.ensure_together(cx);
                self.ensure_kept(&view, cx);
                self.ensure_deletion(&view, cx);
                // Les couleurs de son film, sans attendre son image ; le nom que le retour dira d'elle.
                film::show(view.halo_url.as_deref().or(view.poster_url.as_deref()), cx);
                tentacle_gpui_kit::comeback::name(view.name.clone(), cx);
                let art = StageArt::fetch(&view, window, cx);
                let holding = self.arrival.holding(art.settled(), window);
                // La porte d'arrivée (`arrival.rs`) ; les sections viennent une fois la fiche montrée.
                let revealed = self.report_arrival(holding, art.backdrop.image().is_some(), cx);
                let arrived = revealed || self.scroll.offset().y < gpui::px(-1.0);
                if !holding && arrived {
                    self.sections_ready = true;
                    self.ensure_seasons(&view, cx);
                    self.ensure_rows(&view, cx);
                }
                // L'ARRIVÉE : rien ne se montre avant que le décor, l'affiche et le logo soient décodés.
                if holding {
                    stage::placeholder(&geometry, Some(&view)).into_any_element()
                } else {
                    let scrim =
                        veils::scrim_image(&mut self.scrim, &geometry, art.backdrop.image().is_none(), window, cx);
                    // La lueur de raccord : sombre seulement (en clair, la scène s'arrête net).
                    let glow = art.halo.image().filter(|_| !geometry.light).and_then(|halo| {
                        self.glow
                            .get(halo, geometry.picture_width(), geometry.glow_height(), window, cx)
                    });
                    let cascade = self.arrival.cascade();
                    // Le vol de l'affiche : il part quand la fiche se montre, et s'oublie une fois retiré.
                    let target = poster::target(&view, &geometry);
                    let flying = match (&mut self.flight, target) {
                        (Some(flight), Some(target)) => {
                            let poster = art.poster.image().cloned().zip(view.poster_url.clone());
                            flight.element(target, poster, revealed, window, cx)
                        }
                        _ => None,
                    };
                    if self.flight.as_ref().is_some_and(|flight| flight.over()) || target.is_none() {
                        self.flight = None;
                    }
                    let shown = (cascade, self.flight.as_ref().is_some_and(|f| f.conceals_poster()));
                    stage::scene(self, &view, (&art, &geometry), (scrim, glow), shown, window, cx)
                        .children(flying)
                        .into_any_element()
                }
            }
        };
        // « Voir les images » se pose par-dessus la page, hors de son défilement ; sinon la barre de la sélection.
        let shown = self.view.get().cloned();
        let overlay =
            (shown.and_then(|view| viewer::overlay(self, &view, window, cx))).or_else(|| selection::bar(self, cx));
        self.reveals.end(window);
        div()
            .relative()
            .size_full()
            .child(
                div()
                    .id("detail-scroll")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .child(div().pl(page::bleed()).child(body)),
            )
            .child(div().absolute().inset_0().left(page::bleed()).children(overlay))
    }
}
