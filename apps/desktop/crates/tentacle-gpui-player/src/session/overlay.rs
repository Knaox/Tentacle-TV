//! La COQUILLE DE LECTURE vue par l'habillage : un pas du moteur (`overlayFrame`) rend ce qu'il
//! faut montrer (bouton de saut d'un passage et son décompte, carte de la suite) et les gestes à
//! jouer (un saut, l'épisode suivant, la fin). L'écran ne décide rien : il donne ses faits, il
//! montre, il obéit.
//!
//! Quand donner ses faits : à la cadence que le MOTEUR demande (`frame_in_ms` : 250 ms pendant un
//! décompte, une seconde sinon), et tout de suite quand le lecteur dit un fait qui n'attend pas
//! (première image, saut atterri, pause ou reprise, fin) ou que l'habillage paraît ou se retire.

use std::cell::Cell;
use std::time::{Duration, Instant};

use gpui::{App, Context, Entity, EventEmitter, Subscription};
use serde_json::Value;
use tentacle_client::{
    Client, PlaybackOverlayEffect, PlaybackOverlayFacts, PlaybackOverlayGesture, PlaybackOverlayView,
    PlaybackSegmentsResponse,
};

use super::WatchSession;
use super::engine::{overlay_close, overlay_frame, segments};
use crate::contract::{PlayerNotice, PlayerPhase};
use crate::video::Player;

thread_local! {
    static NEXT_SESSION: Cell<u64> = const { Cell::new(0) };
}

/// Le battement tient entre ces bornes, quoi que dise la vue.
const FRAME_MS: (f64, f64) = (100.0, 5_000.0);

pub struct Overlay {
    client: Client,
    player: Entity<Player>,
    watch: Entity<WatchSession>,
    /// L'identité de cette coquille chez le moteur (« lecture-N »).
    id: String,
    /// Ce que le moteur dit de montrer, et quand il l'a dit (les décomptes s'y repèrent).
    pub view: Option<(PlaybackOverlayView, Instant)>,
    passages: Option<PlaybackSegmentsResponse>,
    passages_asked: bool,
    busy: bool,
    controls_visible: bool,
    _subscriptions: [Subscription; 2],
}

impl EventEmitter<PlaybackOverlayEffect> for Overlay {}

impl Overlay {
    pub fn new(client: Client, player: Entity<Player>, watch: Entity<WatchSession>, cx: &mut Context<Self>) -> Self {
        let on_notice = cx.subscribe(&player, |this: &mut Self, _, notice: &PlayerNotice, cx| {
            if matches!(
                notice,
                PlayerNotice::FirstFrame { .. }
                    | PlayerNotice::SeekCompleted { .. }
                    | PlayerNotice::PlayStateChanged { .. }
                    | PlayerNotice::Ended { .. }
            ) {
                this.step(None, cx);
            }
        });
        // La coquille lâchée : le moteur ferme la sienne.
        let on_release = cx.on_release(|this: &mut Self, cx: &mut App| {
            let (client, id) = (this.client.clone(), this.id.clone());
            cx.spawn(async move |_| overlay_close(&client, &id).await).detach();
        });
        // Le battement : le moteur dit dans combien de temps il veut ses faits.
        cx.spawn(async move |this, cx| {
            loop {
                let Ok(wait) = this.update(cx, |this, _| {
                    this.view.as_ref().map_or(1_000.0, |(view, _)| view.frame_in_ms)
                }) else {
                    return;
                };
                let wait = Duration::from_millis(wait.clamp(FRAME_MS.0, FRAME_MS.1) as u64);
                cx.background_executor().timer(wait).await;
                if this.update(cx, |this, cx| this.step(None, cx)).is_err() {
                    return;
                }
            }
        })
        .detach();
        let id = NEXT_SESSION.with(|next| {
            next.set(next.get() + 1);
            format!("lecture-{}", next.get())
        });
        Self {
            client,
            player,
            watch,
            id,
            view: None,
            passages: None,
            passages_asked: false,
            busy: false,
            controls_visible: true,
            _subscriptions: [on_notice, on_release],
        }
    }

    /// L'habillage paraît ou se retire : le moteur le sait tout de suite (un bouton de saut se
    /// replace, un décompte se tient).
    pub fn set_controls_visible(&mut self, visible: bool, cx: &mut Context<Self>) {
        if self.controls_visible != visible {
            self.controls_visible = visible;
            self.step(None, cx);
        }
    }

    /// Les passages du titre (intro, générique…), demandés une fois le titre connu.
    fn ask_passages(&mut self, item_id: &str, cx: &mut Context<Self>) {
        if self.passages_asked {
            return;
        }
        self.passages_asked = true;
        let (client, item_id) = (self.client.clone(), item_id.to_owned());
        cx.spawn(async move |this, cx| {
            let loaded = segments(&client, &item_id).await;
            let _ = this.update(cx, |this, cx| {
                this.passages = loaded;
                this.step(None, cx);
            });
        })
        .detach();
    }

    /// Un pas : les faits du moment, et le geste de l'utilisateur s'il y en a un. Un pas en vol
    /// absorbe les faits suivants (le prochain les reprendra) ; un geste, lui, part toujours.
    pub fn step(&mut self, gesture: Option<PlaybackOverlayGesture>, cx: &mut Context<Self>) {
        if gesture.is_none() && self.busy {
            return;
        }
        let Some(Ok(watch)) = self.watch.read(cx).watch.clone() else {
            return;
        };
        self.ask_passages(&watch.item_id, cx);
        let state = self.player.read(cx).state();
        let passages = self.passages.as_ref();
        let facts = PlaybackOverlayFacts {
            item_id: Some(watch.item_id.clone()),
            is_episode: watch.is_episode,
            has_next_episode: watch.next_episode.is_some(),
            position_seconds: state.position_seconds,
            duration_seconds: state.duration_seconds,
            has_started: state.started,
            playback_ended: state.phase == PlayerPhase::Ended,
            segments: passages.map(|passages| passages.segments.clone()).unwrap_or_default(),
            runtime_ms: passages
                .map(|passages| passages.runtime_ms)
                .filter(|runtime| *runtime > 0.0),
            library_id: passages.and_then(|passages| passages.library_id.clone()),
            group_session: None,
            group_skip: None,
            group_skip_held: None,
            scrubbing: None,
            controls_visible: Some(self.controls_visible),
            // Les réglages de lecture du compte : lus avec tolérance par le moteur (un champ
            // absent retombe sur son défaut).
            settings: Value::Object(Default::default()),
            proposes_skip: false,
        };
        self.busy = true;
        let (client, id) = (self.client.clone(), self.id.clone());
        cx.spawn(async move |this, cx| {
            let next = overlay_frame(&client, &id, facts, gesture).await;
            let _ = this.update(cx, |this, cx| {
                this.busy = false;
                let Some(next) = next else { return };
                for effect in next.effects.iter().copied() {
                    cx.emit(effect);
                }
                // Une vue identique ne redessine rien (un battement par seconde).
                if this.view.as_ref().map(|(view, _)| view) != Some(&next) {
                    this.view = Some((next, Instant::now()));
                    cx.notify();
                }
            });
        })
        .detach();
    }
}
