//! Le panneau « Épisodes » de la scène : demandé au MOTEUR (`watchEpisodes`) à l'ouverture et à
//! chaque changement de saison ; choisir un épisode lance sa lecture à la place de celle-ci.

use std::cell::{Cell, RefCell};

use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, ScrollHandle, StatefulInteractiveElement, Styled, Window,
    div,
};
use tentacle_client::PlaybackEpisodesPanel;
use tentacle_gpui_kit::{motion, route, t, theme};

use super::PlayerStage;
use crate::chrome::episodes::{episode_row, frame, list, note, season_tab};
use crate::chrome::panel::{close_button, head};
use crate::chrome::season_strip::{arrows, reveal, strip};
use crate::chrome::{Panel, View};
use crate::session::engine::watch_episodes;

/// Ce que le panneau sait : la saison choisie (`None` : celle de l'épisode en lecture) et la
/// dernière réponse du moteur.
#[derive(Default)]
pub(super) struct EpisodesState {
    season: Option<String>,
    loaded: Option<PlaybackEpisodesPanel>,
    /// Chaque demande porte un numéro : une réponse dépassée s'écarte.
    request: u64,
    /// La liste et la bande des saisons, suivies (H-25) : l'épisode en cours centré UNE fois par
    /// ouverture (`placed`), la saison affichée ramenée dans le champ à chaque changement.
    list: ScrollHandle,
    band: ScrollHandle,
    /// La réponse en main est-elle celle de cette ouverture ? Seule elle place l'épisode.
    fresh: bool,
    placed: Cell<bool>,
    shown_season: RefCell<Option<String>>,
}

impl PlayerStage {
    /// (Re)demande le panneau au moteur, pour la saison choisie.
    pub(super) fn load_episodes(&mut self, cx: &mut Context<Self>) {
        let Some(playing) = &self.playing else { return };
        let session = playing.session.read(cx);
        let Some(Ok(watch)) = session.watch.clone() else { return };
        let Some(series_id) = watch.series_id.clone() else {
            return;
        };
        let client = session.client();
        self.episodes.request += 1;
        let (request, season) = (self.episodes.request, self.episodes.season.clone());
        cx.spawn(async move |this, cx| {
            let loaded = watch_episodes(&client, &series_id, season, &watch.item_id, watch.season_id.clone()).await;
            let _ = this.update(cx, |stage, cx| {
                if stage.episodes.request == request {
                    stage.episodes.loaded = loaded.ok();
                    stage.episodes.fresh = true;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn choose_season(&mut self, season: String, cx: &mut Context<Self>) {
        self.episodes.season = Some(season);
        self.load_episodes(cx);
    }

    /// Un épisode choisi : celui qu'on regarde referme le panneau, un autre le remplace.
    fn choose_episode(&mut self, item_id: String, playing: bool, cx: &mut Context<Self>) {
        self.chrome.panel = None;
        cx.notify();
        if !playing {
            route::replace(format!("/watch/{item_id}"), cx);
        }
    }

    pub(super) fn episodes_panel(&self, view: &View, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let close = close_button("episodes-close").on_click(cx.listener(|stage, _, _, cx| {
            stage.chrome.panel = None;
            cx.notify();
        }));
        // `!pl-4` : l'en-tête de ce panneau commence à 16 px.
        let mut panel =
            frame(view.size.height).child(head(t!("player:panels.episodesTitle"), close).pl(gpui::px(16.0)));
        let mut rows = list("player-episodes-list", &self.episodes.list);
        self.place(window);
        match &self.episodes.loaded {
            Some(loaded) => {
                if loaded.seasons.len() > 1 {
                    let mut band = strip("player-seasons", &self.episodes.band);
                    for season in &loaded.seasons {
                        let id = season.id.clone();
                        band = band.child(
                            season_tab(season, window, cx)
                                .on_click(cx.listener(move |stage, _, _, cx| stage.choose_season(id.clone(), cx))),
                        );
                    }
                    // Survolée, ses flèches de bord paraissent du côté qui déborde (150 ms).
                    let (level, track) = motion::hover(
                        "player-seasons.hover",
                        (theme::DURATION_HOVER, theme::DURATION_HOVER),
                        theme::ease_css(),
                        window,
                        cx,
                    );
                    let edges = arrows(&self.episodes.band, level, window, cx);
                    panel = panel.child(
                        div()
                            .id("player-seasons-zone")
                            .relative()
                            .flex_none()
                            .on_hover(track)
                            .child(band)
                            .children(edges),
                    );
                }
                if loaded.episodes.is_empty() {
                    rows = rows.child(note(t!("player:noEpisodes")));
                }
                for episode in &loaded.episodes {
                    let (id, playing) = (episode.item_id.clone(), episode.playing);
                    rows =
                        rows.child(episode_row(episode, window, cx).on_click(
                            cx.listener(move |stage, _, _, cx| stage.choose_episode(id.clone(), playing, cx)),
                        ));
                }
            }
            // Pas encore lu (ou refusé) : le panneau reste, jamais une erreur sur la vidéo.
            None => rows = rows.child(note(t!("player:loading"))),
        }
        panel.child(rows)
    }

    /// Ouvre ou ferme le panneau des épisodes ; l'ouvrir le (re)demande pour la saison en lecture.
    pub(super) fn toggle_episodes(&mut self, cx: &mut Context<Self>) {
        self.toggle_panel(Panel::Episodes, cx);
        if self.chrome.panel == Some(Panel::Episodes) {
            self.episodes.season = None;
            self.episodes.fresh = false;
            self.episodes.placed.set(false);
            self.episodes.shown_season.replace(None);
            self.load_episodes(cx);
        }
    }

    /// Au rendu : l'épisode en cours centré dans la liste (une fois par ouverture), la saison
    /// affichée dans le champ de la bande. Leur place vient de l'image d'avant : tant qu'elle
    /// n'est pas connue, une image de plus est demandée.
    fn place(&self, window: &mut Window) {
        let Some(loaded) = &self.episodes.loaded else { return };
        if self.episodes.fresh && !self.episodes.placed.get() {
            let count = loaded.episodes.len();
            // La liste dessinée est-elle déjà celle-ci (autant de lignes) ?
            let drawn = count > 0
                && self.episodes.list.bounds_for_item(count - 1).is_some()
                && self.episodes.list.bounds_for_item(count).is_none();
            match loaded.episodes.iter().position(|episode| episode.playing) {
                Some(ix) if drawn => self.episodes.placed.set(reveal(&self.episodes.list, ix, false)),
                Some(_) => window.request_animation_frame(),
                None => self.episodes.placed.set(true),
            }
            if !self.episodes.placed.get() {
                window.request_animation_frame();
            }
        }
        let selected = loaded.seasons.iter().position(|season| season.selected);
        if let Some(ix) = selected.filter(|_| loaded.seasons.len() > 1) {
            let id = loaded.seasons[ix].id.clone();
            if self.episodes.shown_season.borrow().as_ref() != Some(&id) {
                if reveal(&self.episodes.band, ix, true) {
                    self.episodes.shown_season.replace(Some(id));
                }
                window.request_animation_frame();
            }
        }
    }
}
