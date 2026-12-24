//! La lecture BRANCHÉE sur la scène : la séance du moteur, la coquille de lecture, « Vous regardez
//! encore ? », et ce que la scène écoute de chacune.

use std::time::Instant;

use gpui::{AppContext, Context, Entity};
use tentacle_client::Client;

use super::{PlayerStage, Playing, WatchTarget, end_rating};
use crate::contract::PlayerNotice;
use crate::session::still_watching::StillWatching;
use crate::session::{Overlay, WatchSession};
use crate::video::Player;

impl PlayerStage {
    pub fn is_open(&self) -> bool {
        self.playing.is_some()
    }

    /// Le lecteur et la séance en cours (l'habillage, Watch Together, le panneau de débogage).
    pub fn player(&self) -> Option<&Entity<Player>> {
        self.playing.as_ref().map(|playing| &playing.player)
    }

    pub fn session(&self) -> Option<&Entity<WatchSession>> {
        self.playing.as_ref().map(|playing| &playing.session)
    }

    /// La séance, la coquille de lecture et leurs écoutes, sur ce lecteur : à l'ouverture, ou
    /// quand l'épisode suivant s'enchaîne DANS la fenêtre PiP (le même lecteur, la couche prêtée).
    pub(super) fn attach(
        &mut self,
        target: WatchTarget,
        client: Client,
        player: Entity<Player>,
        cx: &mut Context<Self>,
    ) {
        let item_id = target.item_id.clone();
        let session = cx.new(|cx| WatchSession::open(client.clone(), player.clone(), item_id, cx));
        // La version de la fiche : la séance la négocie à la place de la première source (avant sa tâche).
        session.update(cx, |session, _| {
            session.version = target.version.clone();
            session.start = target.start;
        });
        let still = cx.new(|cx| StillWatching::new(client.clone(), player.clone(), cx));
        let overlay = cx.new(|cx| Overlay::new(client, player.clone(), session.clone(), cx));
        let observers = [
            cx.observe(&player, |stage, player, cx| {
                // `useControlsAutoHide` : lecture ↔ pause réarme le masquage.
                let state = player.read(cx).state();
                let (paused, muted, inert) = (state.paused, state.muted || state.volume <= 0.0, !state.started);
                let now = Instant::now();
                if let Some(kind) = stage.chrome.flash_rule.decide(paused, muted, inert, now) {
                    stage.chrome.flash = Some((kind, now));
                }
                if paused != stage.was_paused {
                    stage.was_paused = paused;
                    stage.wake(cx);
                }
                let dressed = stage.chrome.presence.mounted(now);
                let seen = stage.chrome.drawn.changed_by(player.read(cx).state(), dressed);
                stage.after_player_step(cx);
                if seen {
                    cx.notify();
                }
            }),
            cx.observe(&session, |stage, _, cx| {
                stage.sync_pip_title(cx);
                stage.sync_system_media(cx);
                stage.check_quality_drop(cx);
                stage.watch_failures(cx);
                stage.follow_detour(cx);
                stage.render_wt(cx);
                cx.notify();
            }),
            cx.observe(&overlay, |stage, overlay, cx| stage.on_overlay_changed(&overlay, cx)),
            cx.observe(&still, |_, _, cx| cx.notify()),
            cx.subscribe(&overlay, |stage, _, effect, cx| stage.on_overlay_effect(effect, cx)),
            cx.subscribe(&player, |stage, _, notice: &PlayerNotice, cx| {
                stage.on_player_notice(notice, cx)
            }),
        ];
        self.playing = Some(Playing {
            target,
            player,
            session,
            overlay,
            still,
            _observers: observers,
        });
        self.reset_problem();
        self.end_rating = end_rating::EndRating::default();
    }
}
