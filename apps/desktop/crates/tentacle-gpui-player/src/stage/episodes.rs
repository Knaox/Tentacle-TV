//! LE RAYON des épisodes dans la scène : demandé au MOTEUR (`watchEpisodes`) à l'ouverture et pour chaque saison ;
//! choisir un épisode lance sa lecture à la place de celle-ci.
//!
//! **Changer de saison ne s'attend pas** : une saison lue reste en main tant que le rayon est ouvert, ses deux voisines
//! se lisent d'avance, et les images glissent du côté où l'on va. **Un épisode visé se prépare** (`session/ahead`) :
//! le même aller-retour donne son résumé, et sa lecture part sans attendre.

use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{Context, ScrollHandle, SharedString, Task, Window};
use tentacle_client::PlaybackEpisodesPanel;
use tentacle_gpui_kit::motion::spring::{Clock, Sprung};
use tentacle_gpui_kit::route;

use super::PlayerStage;
use super::episodes_turn::Turn;
use crate::chrome::season_strip::Rule;
use crate::chrome::{Panel, View};
use crate::session::engine::{episode_picture, watch_episodes, watch_item};

/// Le pointeur posé sur une carte : elle se prépare, puis son résumé paraît.
const AIM: Duration = Duration::from_millis(150);
const TELL: Duration = Duration::from_millis(200);
/// Les images d'avant, à demi éteintes tant que la saison demandée n'est pas là.
pub(super) const WAITING: f32 = 0.35;

/// Ce que le rayon sait, le temps qu'il est ouvert.
#[derive(Default)]
pub(super) struct EpisodesState {
    /// La saison choisie (`None` : celle de l'épisode en lecture).
    season: Option<String>,
    pub loaded: Option<Rc<PlaybackEpisodesPanel>>,
    /// Les saisons déjà lues ; les images en grand, les résumés, par épisode.
    kept: HashMap<String, Rc<PlaybackEpisodesPanel>>,
    pub pictures: HashMap<String, String>,
    pub summaries: HashMap<String, Option<SharedString>>,
    /// Chaque demande porte un numéro : une réponse dépassée s'écarte.
    request: u64,
    pub list: ScrollHandle,
    pub band: ScrollHandle,
    pub rule: Rule,
    /// Le défilement en route.
    pub glide: Option<(Sprung, Clock)>,
    pub turn: Option<Turn>,
    /// La saison d'avant, le temps qu'elle s'en aille : ses épisodes, où ils étaient, ce qu'on en voyait.
    pub leaving: Option<(Rc<PlaybackEpisodesPanel>, f32, f32)>,
    /// La saison demandée n'est pas encore là : les images d'avant s'éteignent à demi.
    pub waiting: bool,
    /// La saison déjà placée sur son épisode ; celle déjà ramenée dans la bande.
    pub placed: Option<String>,
    pub revealed: Option<String>,
    /// La carte sous le pointeur, ce qu'on lui prépare, celle dont le résumé se montre.
    aimed: Option<String>,
    aiming: Option<Task<()>>,
    pub told: Option<String>,
}

impl EpisodesState {
    /// La saison qu'on montre, ou qu'on vient de demander : son nom s'allume au clic.
    pub fn shown(&self) -> Option<&str> {
        let loaded = self.loaded.as_ref()?;
        self.season.as_deref().or(loaded.season_id.as_deref())
    }

    pub fn rank_of(&self, season: &str) -> Option<usize> {
        let loaded = self.loaded.as_ref()?;
        loaded.seasons.iter().position(|known| known.id == season)
    }
}

impl PlayerStage {
    /// Demande au moteur la saison `season` (`None` : celle de l'épisode en lecture). `show` : à montrer dès qu'elle est
    /// là ; sinon, elle se garde.
    fn load_season(&mut self, season: Option<String>, show: bool, cx: &mut Context<Self>) {
        let Some(playing) = &self.playing else { return };
        let session = playing.session.read(cx);
        let Some(Ok(watch)) = session.watch.clone() else { return };
        let Some(series_id) = watch.series_id.clone() else {
            return;
        };
        let client = session.client();
        if show {
            self.episodes.request += 1;
        }
        let request = self.episodes.request;
        cx.spawn(async move |this, cx| {
            let loaded = watch_episodes(&client, &series_id, season, &watch.item_id, watch.season_id.clone()).await;
            let mut pictures = Vec::new();
            for episode in loaded.iter().flat_map(|panel| &panel.episodes) {
                if episode.image_url.is_some()
                    && let Some(url) = episode_picture(&client, &episode.item_id).await
                {
                    pictures.push((episode.item_id.clone(), url));
                }
            }
            let _ = this.update(cx, |stage, cx| {
                stage.episodes.pictures.extend(pictures);
                let Ok(panel) = loaded.map(Rc::new) else {
                    stage.episodes.waiting &= !(show && stage.episodes.request == request);
                    return;
                };
                if !show {
                    stage.warm_season(&panel, cx);
                }
                if let Some(id) = &panel.season_id {
                    stage.episodes.kept.insert(id.clone(), panel.clone());
                }
                if show && stage.episodes.request == request {
                    stage.show_season(panel, cx);
                }
            });
        })
        .detach();
    }

    /// Cette saison prend le rayon ; ses voisines se lisent d'avance.
    fn show_season(&mut self, panel: Rc<PlaybackEpisodesPanel>, cx: &mut Context<Self>) {
        let before = self.episodes.loaded.as_ref().map(|panel| panel.season_id.clone());
        if before.as_ref() == Some(&panel.season_id) {
            // La même, plus fraîche : rien ne bouge.
            self.episodes.loaded = Some(panel.clone());
            cx.notify();
            return self.read_neighbours(&panel, cx);
        }
        let before = before.flatten().and_then(|id| self.episodes.rank_of(&id));
        let after = panel.seasons.iter().position(|season| season.selected);
        // D'où l'on va : vers la droite pour une saison suivante. À l'ouverture, elles montent avec le rayon.
        let side = match (before, after) {
            (Some(before), Some(after)) if before != after => (after as f32 - before as f32).signum(),
            _ => 0.0,
        };
        self.episodes.turn = Some(Turn {
            side,
            since: Instant::now(),
        });
        let seen = if std::mem::take(&mut self.episodes.waiting) {
            WAITING
        } else {
            1.0
        };
        let scrolled = -f32::from(self.episodes.list.offset().x);
        self.episodes.leaving = self.episodes.loaded.take().map(|panel| (panel, scrolled, seen));
        self.episodes.glide = None;
        self.episodes.told = None;
        self.episodes.season = panel.season_id.clone();
        self.episodes.loaded = Some(panel.clone());
        cx.notify();
        self.read_neighbours(&panel, cx);
    }

    /// Les saisons d'à côté, lues d'avance : y aller ne s'attend pas.
    fn read_neighbours(&mut self, panel: &PlaybackEpisodesPanel, cx: &mut Context<Self>) {
        let after = panel.seasons.iter().position(|season| season.selected);
        let near = after.map_or(0..0, |rank| rank.saturating_sub(1)..(rank + 2).min(panel.seasons.len()));
        for season in &panel.seasons[near] {
            if !self.episodes.kept.contains_key(&season.id) {
                self.load_season(Some(season.id.clone()), false, cx);
            }
        }
    }

    pub(super) fn choose_season(&mut self, season: String, cx: &mut Context<Self>) {
        if self.episodes.shown() == Some(season.as_str()) {
            return;
        }
        self.episodes.season = Some(season.clone());
        match self.episodes.kept.get(&season).cloned() {
            Some(panel) => {
                self.episodes.request += 1;
                self.show_season(panel, cx);
            }
            None => {
                self.episodes.waiting = true;
                self.load_season(Some(season), true, cx);
            }
        }
        cx.notify();
    }

    /// Un épisode choisi : celui qu'on regarde referme le rayon, un autre le remplace.
    pub(super) fn choose_episode(&mut self, item_id: String, playing: bool, cx: &mut Context<Self>) {
        self.chrome.panel = None;
        cx.notify();
        if !playing {
            self.chain_to(item_id, cx);
        }
    }

    /// Ouvre ou ferme le rayon ; l'ouvrir le (re)demande pour la saison en lecture.
    pub(super) fn toggle_episodes(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.toggle_panel(Panel::Episodes, window, cx);
        if self.chrome.panel == Some(Panel::Episodes) {
            // Ce qu'une ouverture d'avant a lu se montre tout de suite ; la réponse qui vient le remet à jour.
            let watch = self.playing.as_ref().and_then(|playing| {
                let watch = playing.session.read(cx).watch.as_ref()?.as_ref().ok()?;
                watch.season_id.clone()
            });
            let before = std::mem::take(&mut self.episodes);
            self.episodes = EpisodesState {
                loaded: watch.and_then(|season| before.kept.get(&season).cloned()),
                kept: before.kept,
                pictures: before.pictures,
                summaries: before.summaries,
                request: before.request,
                ..EpisodesState::default()
            };
            self.load_season(None, true, cx);
        }
    }

    /// Le pointeur se pose sur une carte, ou la quitte.
    pub(super) fn aim_episode(&mut self, item_id: &str, playing: bool, hovered: bool, cx: &mut Context<Self>) {
        if !hovered {
            // Celle d'à côté a pu le prendre avant que celle-ci ne le rende.
            if self.episodes.aimed.as_deref() == Some(item_id) {
                self.episodes.aimed = None;
                self.episodes.aiming = None;
                self.episodes.told = None;
                cx.notify();
            }
            return;
        }
        self.episodes.aimed = Some(item_id.to_owned());
        self.episodes.told = None;
        let known = self.episodes.summaries.contains_key(item_id);
        let client = self.playing.as_ref().map(|playing| playing.session.read(cx).client());
        let item = item_id.to_owned();
        self.episodes.aiming = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(AIM).await;
            if !playing {
                cx.update(|cx| route::prepare(&format!("/watch/{item}"), cx));
            }
            if !known && let Some(client) = client {
                let watch = match crate::session::ahead::underway(&item) {
                    Some(watch) => watch.await,
                    None => None,
                };
                let watch = match watch {
                    Some(watch) => Some(watch),
                    None => watch_item(&client, &item).await.ok().map(Rc::new),
                };
                let words = watch.as_ref().and_then(|watch| watch.item.get("Overview")?.as_str());
                let words = words.map(str::trim).filter(|words| !words.is_empty());
                let words = words.map(|words| SharedString::from(words.to_owned()));
                let _ = this.update(cx, |stage, _| stage.episodes.summaries.insert(item.clone(), words));
            }
            cx.background_executor().timer(TELL).await;
            let _ = this.update(cx, |stage, cx| {
                stage.episodes.told = Some(item);
                cx.notify();
            });
        }));
        cx.notify();
    }

    /// La part lue de l'épisode en cours, telle que le lecteur la connaît.
    pub(super) fn live_part(view: &View, scrub: Option<f32>) -> Option<f32> {
        (view.duration > 0.0).then(|| view.progress(scrub))
    }
}
