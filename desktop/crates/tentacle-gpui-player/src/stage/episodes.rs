//! Le panneau « Épisodes » de la scène : demandé au MOTEUR (`watchEpisodes`) à l'ouverture et à
//! chaque changement de saison ; choisir un épisode lance sa lecture à la place de celle-ci.

use gpui::{Context, IntoElement, ParentElement, StatefulInteractiveElement, Styled, Window};
use tentacle_client::PlaybackEpisodesPanel;
use tentacle_gpui_kit::{route, t};

use super::PlayerStage;
use crate::chrome::episodes::{episode_row, frame, list, note, season_tab, seasons};
use crate::chrome::panel::{close_button, head};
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
        let mut rows = list("player-episodes-list");
        match &self.episodes.loaded {
            Some(loaded) => {
                if loaded.seasons.len() > 1 {
                    let mut band = seasons("player-seasons");
                    for season in &loaded.seasons {
                        let id = season.id.clone();
                        band = band.child(
                            season_tab(season, window, cx)
                                .on_click(cx.listener(move |stage, _, _, cx| stage.choose_season(id.clone(), cx))),
                        );
                    }
                    panel = panel.child(band);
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
            self.load_episodes(cx);
        }
    }
}
