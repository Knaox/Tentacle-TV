//! LES PASSAGES ET LA SUITE : le bouton de saut (intro, résumé, générique), son décompte, la carte de l'épisode suivant.
//! La règle est à côté (`playback::overlay`) ; ici, son fil : un pas à la cadence qu'elle demande (250 ms pendant un
//! décompte, une seconde sinon), et tout de suite quand un fait n'attend pas (première image, saut atterri, pause, fin)
//! ou que les commandes paraissent.

use serde_json::Value;

use super::order::PlayerOrder;
use super::report::PlayerPhase;
use super::seat::Seat;
use super::view::{PlayerExit, PlayerSessionNews};
use crate::accounts::handheld::playback::kept_settings;
use crate::accounts::playback_prefs::{PlaybackPrefsIntent, handle_playback_prefs};
use crate::context::CoreContext;
use crate::playback::overlay::{
    PlaybackOverlayEffect, PlaybackOverlayFacts, PlaybackOverlayGesture, PlaybackOverlayView, overlay_close,
    overlay_frame,
};
use crate::playback::segments::{PlaybackSegmentsResponse, load_playback_segments};
use crate::watch_together::playback_link::{apply_overlay_effects, fill_overlay_facts};

/// Le battement tient entre ces bornes, quoi que dise la vue.
const FRAME_MS: (f64, f64) = (100.0, 5_000.0);

pub(super) struct Passages {
    pub view: Option<PlaybackOverlayView>,
    segments: Option<PlaybackSegmentsResponse>,
    asked: bool,
    controls_visible: bool,
    /// Les réglages de lecture du compte ; vide : ceux d'office.
    settings: Value,
}

impl Default for Passages {
    fn default() -> Self {
        Self {
            view: None,
            segments: None,
            asked: false,
            controls_visible: true,
            settings: Value::Object(serde_json::Map::new()),
        }
    }
}

/// Les réglages de lecture du compte ; `None` : il ne les a pas rendus, ceux d'office valent.
async fn account_settings(context: &CoreContext) -> Option<Value> {
    let settings = match handle_playback_prefs(context, PlaybackPrefsIntent::PlaybackPrefs).await {
        Ok(answer) => answer.view().settings,
        // Le compte ne répond pas : ce qu'une app de poche en a gardé (les autres n'en gardent rien).
        Err(_) => kept_settings(context).await?,
    };
    serde_json::to_value(settings).ok()
}

impl Seat {
    /// La clé de cette coquille chez la règle.
    fn overlay_key(&self) -> String {
        format!("seance-{}", self.id)
    }

    pub(super) fn follow_passages(&self) {
        let seat = self.clone();
        self.spawn(async move {
            loop {
                let wait = seat.with(|session| session.passages.view.as_ref().map_or(1_000.0, |view| view.frame_in_ms));
                let Some(wait) = wait else { return };
                // Une durée bornée, en millisecondes entières.
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                let wait = wait.clamp(FRAME_MS.0, FRAME_MS.1) as u64;
                seat.context.timers.wait(wait).await;
                seat.overlay_step(None);
            }
        });
    }

    /// Les passages du titre, et les réglages du compte s'il faut les suivre : demandés une fois le titre connu.
    fn ask_passages(&self, item_id: &str) {
        let asked = self.with(|session| {
            let asked = std::mem::replace(&mut session.passages.asked, true);
            (asked, session.setup.account_passages)
        });
        let Some((false, account)) = asked else { return };
        let (seat, item_id) = (self.clone(), item_id.to_owned());
        self.spawn(async move {
            let settings = if account {
                account_settings(&seat.context).await
            } else {
                None
            };
            let segments = load_playback_segments(&seat.context, &item_id).await.ok().flatten();
            seat.with(|session| {
                session.passages.segments = segments;
                if let Some(settings) = settings {
                    session.passages.settings = settings;
                }
            });
            seat.overlay_step(None);
        });
    }

    /// Les commandes paraissent ou se retirent.
    pub(super) fn controls(&self, visible: bool) {
        let changed = self.with(|session| {
            let before = std::mem::replace(&mut session.passages.controls_visible, visible);
            before != visible
        });
        if changed == Some(true) {
            self.overlay_step(None);
        }
    }

    /// Un pas : les faits du moment, et le geste s'il y en a un.
    pub(super) fn overlay_step(&self, gesture: Option<PlaybackOverlayGesture>) {
        let facts = self.with(|session| {
            let watch = session.watch()?.clone();
            let (facts, passages) = (&session.facts, &session.passages);
            let segments = passages.segments.as_ref();
            let mut told = PlaybackOverlayFacts {
                item_id: Some(watch.item_id.clone()),
                is_episode: watch.is_episode,
                has_next_episode: watch.next_episode.is_some(),
                position_seconds: session.position(),
                duration_seconds: session.duration(),
                has_started: facts.started,
                playback_ended: facts.phase == PlayerPhase::Ended,
                segments: segments.map(|loaded| loaded.segments.clone()).unwrap_or_default(),
                runtime_ms: segments.map(|loaded| loaded.runtime_ms).filter(|ms| *ms > 0.0),
                library_id: segments.and_then(|loaded| loaded.library_id.clone()),
                group_session: None,
                group_skip: None,
                group_skip_held: None,
                scrubbing: None,
                controls_visible: Some(passages.controls_visible),
                settings: passages.settings.clone(),
                proposes_skip: false,
            };
            // Une salle tenue par l'app : elle la dit, le moteur n'en connaît pas d'autre.
            if let Some(room) = session.room {
                room.fill(&mut told);
            }
            Some(told)
        });
        let Some(mut facts) = facts.flatten() else { return };
        let item_id = facts.item_id.clone().unwrap_or_default();
        self.ask_passages(&item_id);
        // En séance « Regarder ensemble », la salle complète les faits, et entend ce que ce pas lui dit.
        let in_room = fill_overlay_facts(&self.context, &mut facts);
        let mut view = overlay_frame(&self.context, &self.overlay_key(), &facts, gesture);
        if in_room {
            apply_overlay_effects(&self.context, &item_id, &view.effects);
        }
        let effects = std::mem::take(&mut view.effects);
        let changed = self.with(|session| {
            let changed = session.passages.view.as_ref() != Some(&view);
            if changed {
                session.passages.view = Some(view.clone());
            }
            changed
        });
        for effect in effects {
            self.play_effect(effect);
        }
        if changed == Some(true) {
            self.say(PlayerSessionNews::Overlay { view: Box::new(view) });
        }
    }

    fn play_effect(&self, effect: PlaybackOverlayEffect) {
        match effect {
            PlaybackOverlayEffect::Seek { to_ms } => {
                let offset = self.with(|session| session.offset()).unwrap_or(0.0);
                let seconds = (to_ms / 1000.0 - offset).max(0.0);
                self.order(PlayerOrder::Seek { seconds });
            }
            PlaybackOverlayEffect::NextEpisode => self.say(PlayerSessionNews::Leave { to: PlayerExit::Next }),
            PlaybackOverlayEffect::EndOfPlayback => self.say(PlayerSessionNews::Leave { to: PlayerExit::End }),
            // Ce qui regarde une salle : le moteur l'a déjà dit à la sienne, l'app le dit à la sienne.
            _ => self.tell_room(effect),
        }
    }

    pub(super) fn forget_passages(&self) {
        overlay_close(&self.context, &self.overlay_key());
    }
}
