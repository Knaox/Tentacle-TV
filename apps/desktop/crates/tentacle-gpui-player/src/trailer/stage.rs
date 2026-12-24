//! La SCÈNE de la bande-annonce (M-11, « vraiment un vrai lecteur ») : toute la fenêtre, comme le
//! lecteur, la vidéo jouée par le VRAI lecteur (`video::Player` : même cœur de mpv, même surface
//! sous la vue de GPUI, même plein écran) et l'habillage du lecteur (`chrome/`). Ce qu'elle tient :
//! la liste des vidéos du titre, celle qui joue, son état d'attente, et les gestes (`gestures.rs`).
//!
//! **Jamais un rapport de lecture** : aucune séance du moteur (`session::WatchSession`) n'existe
//! ici — le flux relayé est donné tel quel au lecteur, qui ne parle à personne. Rien ne s'écrit
//! dans la reprise ni l'historique du compte.

use std::time::Instant;

use gpui::{App, AppContext, Context, Entity, FocusHandle, Subscription, Window};
use tentacle_client::{
    DiscoveryAnswer, DiscoveryIntent, DiscoveryTrailersAnswer, DiscoveryTrailersIntent, FicheTrailers, TrailerPlayable,
};
use tentacle_gpui_kit::engine;

use super::source::{self, Source};
use super::{Choice, OpenTrailer, choices};
use crate::chrome::ChromeState;
use crate::contract::{LoadRequest, StreamHeader, StreamKind};
use crate::video::Player;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Shown {
    /// La liste ou le flux se préparent (le flux n'est pas encore au lecteur).
    Loading,
    /// Le flux est au lecteur : sa première image, puis la lecture.
    Playing,
    /// Pas de flux relayé, ou le lecteur a échoué : le message, « Réessayer », le lien.
    Unavailable,
}

pub struct TrailerStage {
    pub(crate) action: OpenTrailer,
    pub(crate) choices: Vec<Choice>,
    pub(crate) index: usize,
    pub(crate) shown: Shown,
    pub(crate) player: Entity<Player>,
    pub(crate) focus: FocusHandle,
    /// L'état de l'habillage du lecteur (présence, survol et glisser de la barre, volume, témoins).
    pub(crate) chrome: ChromeState,
    /// Le dernier geste : les commandes s'effacent 3 s après, en lecture.
    pub(crate) last_activity: Instant,
    pub(crate) hide_armed: bool,
    pub(crate) cursor_hide_pending: bool,
    /// Le volume vient de changer au clavier : son curseur se montre un instant.
    pub(crate) volume_nudged: Option<Instant>,
    /// Le plein écran a été pris ICI : la sortie le rend (jamais celui posé avant).
    pub(crate) took_fullscreen: bool,
    /// Le focus est à prendre à la prochaine image ; une modale couvrait la scène à la dernière.
    pub(crate) claim_focus: bool,
    pub(crate) covered: bool,
    was_paused: bool,
    /// L'attente de la première image : son déroulé, si elle est à l'écran, l'image d'où l'on vient.
    pub(super) wait: crate::stage::wait::Wait,
    pub(super) waited: bool,
    pub(super) here: Option<tentacle_gpui_kit::arrival::Picture>,
    pub(super) stall: crate::stage::stall::Stall,
    /// Monte à chaque vidéo demandée : une réponse d'avant s'écarte.
    attempt: u64,
    _observers: [Subscription; 1],
}

impl TrailerStage {
    pub(crate) fn new(action: OpenTrailer, window: &mut Window, cx: &mut Context<Self>) -> Self {
        // Un seul son à la fois : l'aperçu d'une carte s'arrête, une lecture réduite en PiP se met
        // en pause (elle reste où elle est, on la reprend d'un geste).
        crate::preview::player(cx).update(cx, |preview, cx| preview.release_any(cx));
        if let Some(main) = crate::stage::current_player(cx) {
            main.read(cx).pause();
        }
        crate::read_device_settings(cx);
        let player = cx.new(|cx| Player::new(window, cx));
        // Le cœur naît à l'image suivante, le son gardé sur l'appareil posé dessus — le même que
        // celui du lecteur (`stage/sound.rs`) : ce qu'on règle ici vaut pour la suite, et l'inverse.
        crate::stage::sound::prepare_next_frame(&player, window, cx);
        let observers = [cx.observe(&player, |this: &mut Self, player, cx| this.on_player(&player, cx))];
        // La page quittée (fermeture, autre adresse) : le cœur de mpv et la surface sont rendus.
        cx.on_release(|this: &mut Self, cx: &mut App| {
            crate::stage::lights::restore();
            this.player.update(cx, |player, cx| player.stop(cx));
        })
        .detach();
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let mut stage = Self {
            action,
            choices: Vec::new(),
            index: 0,
            shown: Shown::Loading,
            player,
            focus,
            chrome: ChromeState::new(Instant::now()),
            last_activity: Instant::now(),
            hide_armed: false,
            cursor_hide_pending: false,
            volume_nudged: None,
            took_fullscreen: false,
            claim_focus: true,
            covered: false,
            was_paused: true,
            wait: crate::stage::wait::Wait::default(),
            waited: true,
            here: tentacle_gpui_kit::arrival::take_left_picture(),
            stall: crate::stage::stall::Stall::default(),
            attempt: 0,
            _observers: observers,
        };
        stage.fetch_list(window, cx);
        stage
    }

    /// La liste des vidéos du titre (un titre de la bibliothèque), puis la première à montrer.
    /// Un titre absent (page d'extension) n'a pas de liste : sa bande-annonce se demande par sa clé.
    fn fetch_list(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (item_id, lang) = (self.action.item_id.clone(), self.action.lang.clone());
        cx.spawn_in(window, async move |this, cx| {
            let client = cx
                .update(|_, cx| engine::is_installed(cx).then(|| engine::client(cx)))
                .ok()
                .flatten();
            let trailers: Option<FicheTrailers> = match (&client, item_id.is_empty()) {
                (Some(client), false) => {
                    let intent = DiscoveryIntent::Trailers(DiscoveryTrailersIntent::FicheTrailers {
                        item_id,
                        lang: Some(lang),
                        playable: vec![
                            TrailerPlayable::Local,
                            TrailerPlayable::Youtube,
                            TrailerPlayable::Dailymotion,
                        ],
                    });
                    match client.ask(intent).await {
                        Ok(DiscoveryAnswer::Trailers(DiscoveryTrailersAnswer::FicheTrailers(trailers))) => {
                            Some(trailers)
                        }
                        _ => None,
                    }
                }
                _ => None,
            };
            this.update_in(cx, |this, window, cx| {
                if let Some(trailers) = trailers {
                    let (list, index) = choices(&trailers, this.action.trailer_key.as_deref());
                    this.choices = list;
                    this.index = index;
                }
                this.play(this.index, window, cx);
            })
            .ok()
        })
        .detach();
    }

    /// Lit la vidéo `index` : son flux relayé par le serveur, dans le lecteur.
    pub(crate) fn play(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.index = index;
        self.attempt += 1;
        let attempt = self.attempt;
        let choice = self.choices.get(index);
        let relay = choice.and_then(|choice| choice.relay.clone());
        let local = choice.and_then(|choice| choice.local.clone());
        let title = self.action.title.as_deref().and_then(source::title_key);
        let source = match (relay, local, title) {
            (Some(relay), _, _) => Source::Relay(relay),
            (None, Some(item_id), _) => Source::Local { item_id },
            (None, None, Some((tmdb_id, media_type))) => Source::Title { tmdb_id, media_type },
            (None, None, None) => {
                self.shown = Shown::Unavailable;
                return cx.notify();
            }
        };
        self.shown = Shown::Loading;
        self.chrome.scrub = None;
        cx.notify();
        let lang = self.action.lang.clone();
        cx.spawn_in(window, async move |this, cx| {
            let client = cx
                .update(|_, cx| engine::is_installed(cx).then(|| engine::client(cx)))
                .ok()
                .flatten();
            let ready = match (source::bench_stream(), client) {
                (Some(stream), _) => Some(stream),
                (None, Some(client)) => source::ready(&client, source, &lang, cx.background_executor()).await,
                (None, None) => None,
            };
            this.update(cx, |this, cx| {
                if this.attempt != attempt {
                    return;
                }
                let Some(ready) = ready else {
                    this.shown = Shown::Unavailable;
                    return cx.notify();
                };
                let request = this.request(ready);
                this.player.update(cx, |player, cx| player.load(request, cx));
                this.shown = Shown::Playing;
                this.was_paused = true;
                this.chrome.flash_rule = Default::default();
                this.wake(cx);
                cx.notify();
            })
            .ok()
        })
        .detach();
    }

    /// L'ouverture du flux. Les options d'ouverture du lecteur (`video::open_options`) : la réserve, et
    /// sur un HLS (le maître relayé de YouTube) le recul du démuxeur sans lequel un saut exact atterrit
    /// à l'image clé voisine — ±10 s tomberaient à côté.
    fn request(&self, ready: source::Ready) -> LoadRequest {
        let kind = if ready.hls {
            StreamKind::Hls
        } else {
            StreamKind::Progressive
        };
        LoadRequest {
            engine_options: crate::video::open_options(None, ready.hls),
            url: ready.url,
            kind,
            headers: ready
                .headers
                .into_iter()
                .map(|header| StreamHeader {
                    name: header.name,
                    value: header.value,
                })
                .collect(),
            title: self.heading_title(),
            ..LoadRequest::default()
        }
    }

    /// Le nom de la vidéo qui joue, sinon « Bande-annonce ».
    pub(crate) fn heading_title(&self) -> String {
        self.choices
            .get(self.index)
            .map(|choice| choice.name.clone())
            .filter(|name| !name.trim().is_empty())
            .unwrap_or_else(|| tentacle_gpui_kit::t!("common:trailer").to_string())
    }

    /// L'adresse publique de la vidéo (le repli : l'ouvrir sur son site).
    pub(crate) fn public_link(&self) -> Option<String> {
        self.choices
            .get(self.index)
            .map(|choice| choice.url.clone())
            .filter(|url| !url.is_empty())
    }

    /// Le lecteur a changé : témoins, présence des commandes, échec.
    fn on_player(&mut self, player: &Entity<Player>, cx: &mut Context<Self>) {
        let state = player.read(cx).state();
        if self.shown == Shown::Playing && state.error.as_ref().is_some_and(|error| error.fatal) {
            self.shown = Shown::Unavailable;
        }
        let (paused, muted, inert) = (state.paused, state.muted || state.volume <= 0.0, !state.started);
        let now = Instant::now();
        if let Some(kind) = self.chrome.flash_rule.decide(paused, muted, inert, now) {
            self.chrome.flash = Some((kind, now));
        }
        if paused != self.was_paused {
            self.was_paused = paused;
            self.wake(cx);
        }
        let dressed = self.chrome.presence.mounted(now);
        if self.chrome.drawn.changed_by(player.read(cx).state(), dressed) {
            cx.notify();
        }
    }
}
