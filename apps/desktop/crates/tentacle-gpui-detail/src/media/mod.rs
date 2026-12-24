//! LA FICHE d'un titre (`/media/:itemId`) : la scène (l'image du film, son titre géant, les faits, le
//! résumé, les gestes) puis ses sections. Tout vient du moteur (`library.ficheView`), les gestes aussi.
mod actions;
mod arrival;
mod bill;
mod cast;
mod delete;
mod device;
mod device_remove;
mod episode_actions;
pub(crate) mod episode_list;
mod episodes;
mod extras;
mod extras_online;
pub(crate) mod facts;
mod flight;
mod gallery;
pub(crate) mod geometry;
mod gestures;
mod keep;
mod known;
mod overview;
mod panels;
mod rating;
mod ready;
mod reel;
mod reel_data;
mod reel_parts;
mod reveal;
mod rows;
mod season_keys;
mod season_ribbons;
mod seasons;
mod seasons_state;
pub(crate) mod section;
mod sections;
mod selection;
mod stage;
pub(crate) mod state;
mod strip;
mod strip_dress;
mod tech;
pub(crate) mod title;
mod together;
mod trailer_hint;
mod versions;
mod viewer;

use gpui::{
    AnyElement, Context, Entity, IntoElement, Render, ScrollHandle, Subscription, Window, div, point, prelude::*, px,
};
use tentacle_client::FicheView;
use tentacle_gpui_kit::carry::pane::Pane;
use tentacle_gpui_kit::engine::{Loadable, QueryKey, Resource};
use tentacle_gpui_kit::{comeback, page, session};

use crate::ask;
use arrival::Arrival;
use geometry::Geometry;

/// Le paramètre d'adresse qui ouvre une série sur une saison (`DETAIL_SEASON_PARAM`).
pub const SEASON_PARAM: &str = "season";
/// La fraîcheur de la fiche (`useMediaItem` : `staleTime` de 30 s).
pub(crate) const FRESH: std::time::Duration = std::time::Duration::from_secs(30);
/// Celle de ce qui ne bouge guère (similaires, saga, extras, bandes-annonces) : jamais redemandé en rouvrant.
pub(crate) const STEADY: std::time::Duration = std::time::Duration::from_secs(300);

pub struct MediaPage {
    item_id: String,
    /// La saison que l'adresse demande d'ouvrir (`?season=`).
    pub(crate) open_season: Option<String>,
    view: Resource<FicheView>,
    scroll: ScrollHandle,
    /// Ce qui défile, porté d'un bloc (`carry::pane`).
    pane: Pane,
    pub(crate) cast: strip::Strip, // la rangée du générique
    /// La hauteur du texte de la scène : son voile en dépend.
    pub(crate) text_height: tentacle_gpui_kit::paint::scene_veil::TextHeight,
    /// La distribution entière est dépliée.
    pub(crate) cast_open: bool,
    /// La rangée « Images ».
    pub(crate) images: strip::Strip,
    /// Le film en couleurs.
    pub(crate) reel: Option<Entity<reel::ReelView>>,
    arrival: Arrival,
    /// La porte d'arrivée (`usePageArrivalGate`) : la fiche dit elle-même quand elle est prête.
    pub(crate) gate: page::ArrivalClaim,
    /// Le visuel de la carte cliquée, en vol vers la scène.
    flight: Option<flight::Flight>,
    /// Le titre montré avant que la fiche ne réponde ; l'image qui la rejoint.
    pub(crate) known: known::KnownTitle,
    pub(crate) image: known::LateImage,
    /// La scène s'est dessinée une fois : les sections montent à l'image d'après.
    staged: bool,
    pub(crate) rows: rows::RowsState,
    pub(crate) actions: gestures::ActionsState,
    pub(crate) together: together::TogetherState,
    /// La carte que la page de départ a remise (`arrival::hand_over`), rendue au lecteur par « Lire ».
    pub(crate) handed: Option<tentacle_client::CardModel>,
    pub(crate) seasons: seasons_state::SeasonsState,
    overview_open: bool, // le synopsis est déplié (« Voir plus »)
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
    _escape: Subscription,
}

impl MediaPage {
    pub fn new(item_id: String, open_season: Option<String>, _: &mut Window, cx: &mut Context<Self>) -> Self {
        let wanted = item_id.clone();
        // L'origine de l'ouverture : la carte cliquée a dit d'où part son visuel.
        let flight = flight::Flight::take(cx, &item_id);
        page::claim_dark_scene(cx); // son image passe sous la colonne, et reste sombre en clair (`stage`)
        Self {
            view: Resource::cached(
                cx,
                QueryKey::new("detail.view", &item_id),
                FRESH,
                |page| &mut page.view,
                move |client| ask::fiche_view(client, wanted),
            )
            .remembering(QueryKey::new("detail.view", &item_id)),
            pane: Pane::new("detail-scroll", &page::scroll(cx), Self::content, cx),
            scroll: page::scroll(cx),
            cast: Default::default(),
            text_height: Default::default(),
            cast_open: comeback::kept("cast", cx).unwrap_or_default(),
            images: Default::default(),
            reel: None,
            arrival: Arrival::new(flight.is_some(), cx),
            gate: page::claim_arrival(cx),
            handed: tentacle_gpui_kit::arrival::received(cx, &item_id),
            flight,
            known: Default::default(),
            image: Default::default(),
            staged: false,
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
            _escape: cx.observe_keystrokes(|page, event, _, cx| page.escape(&event.keystroke.key, cx)),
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

    /// Amène la première section (le contenu d'une collection) en haut de la page.
    pub(crate) fn scroll_to_sections(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let top = Geometry::of(window).scene_height + section::GAP - 70.0;
        self.scroll.set_offset(point(px(0.0), px(-top)));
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

    pub(crate) const RIBBONS_STRIP: strip::Field = strip::Field {
        read: |page| &page.seasons.ribbons,
        write: |page| &mut page.seasons.ribbons,
    };
    pub(crate) const IMAGES_STRIP: strip::Field = strip::Field {
        read: |page| &page.images,
        write: |page| &mut page.images,
    };

    /// Le ruban d'un film ou d'un épisode, tenu au fait de sa version et de son avancement.
    fn ensure_reel(&mut self, view: &FicheView, cx: &mut Context<Self>) {
        if !matches!(view.kind.as_str(), "Movie" | "Episode" | "Video") {
            return;
        }
        let subject = reel::Subject {
            item_id: view.id.clone(),
            version: self.actions.version.clone(),
            picture: view.backdrop_url.clone().or(view.poster_url.clone()),
            still: view.backdrop_url.clone().or(view.poster_url.clone()),
            seconds: view.runtime_minutes.unwrap_or(0.0) * 60.0,
            progress: view.resume.map(|resume| resume.progress as f32),
        };
        match &self.reel {
            Some(reel) => reel.update(cx, |reel, cx| reel.update(subject, cx)),
            None => self.reel = Some(cx.new(|_| reel::ReelView::new(subject))),
        }
    }

    /// Échap referme d'abord ce qui est ouvert sur la page — le menu, la sélection —, sans la quitter.
    fn escape(&mut self, key: &str, cx: &mut Context<Self>) {
        if key != "escape" || !page::speaks() {
            return;
        }
        if self.deletion.close_menu() || self.seasons.selection.take().is_some() {
            comeback::escape_spent();
            cx.notify();
        }
    }

    pub(crate) fn toggle_overview(&mut self, cx: &mut Context<Self>) {
        self.overview_open = !self.overview_open;
        cx.notify();
    }
}

impl MediaPage {
    /// Ce qui défile : la scène et ses sections.
    fn content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        crate::text::begin(window);
        let geometry = Geometry::of(window);
        // Sous la colonne aussi, la scène s'arrête à son pied.
        page::scene_height(px(geometry.scene_height), cx);
        for strip in [
            &mut self.seasons.strip,
            &mut self.seasons.ribbons,
            &mut self.cast,
            &mut self.images,
            &mut self.rows.extras.strip,
        ] {
            strip.tick(window);
        }
        self.reveals.begin(window);
        if self.tech.turning() {
            window.request_animation_frame();
        }
        if let Some(flight) = &self.flight {
            flight.warm(window, cx);
        }
        let body = match self.view.state() {
            Loadable::Loading => self.waiting(&geometry, window, cx),
            Loadable::Failed(refused) => {
                let refused = refused.clone();
                // L'échec se montre tout de suite.
                self.report_arrival(false, false, cx);
                stage::failed(&geometry, &refused, window, cx).into_any_element()
            }
            Loadable::Ready(view) => {
                let view = view.clone();
                self.ready(&view, &geometry, window, cx)
            }
        };
        self.reveals.end(window);
        div()
            .pl(page::bleed())
            .pr(page::bleed_right())
            // Les sections attendent l'arrivée, ou le premier défilement.
            .children((!self.sections_ready).then(tentacle_gpui_kit::carry::pin))
            .child(body)
            .into_any_element()
    }
}

impl Render for MediaPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // « Voir les images » se pose par-dessus la page, hors de son défilement ; sinon la barre de la sélection.
        let shown = self.view.get().cloned();
        let overlay =
            (shown.and_then(|view| viewer::overlay(self, &view, window, cx))).or_else(|| selection::bar(self, cx));
        div()
            .relative()
            .size_full()
            .child(self.pane.element())
            .child(div().absolute().inset_0().left(page::bleed()).children(overlay))
    }
}
