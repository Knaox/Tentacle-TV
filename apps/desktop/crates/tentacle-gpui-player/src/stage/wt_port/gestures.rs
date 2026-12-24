//! Watch Together — ce que le lecteur RAPPORTE au moteur de synchronisation (`groupSyncDriver.ts` :
//! `playState`, `seeked`, `buffering`, `fatalError`, `autoNextDismiss`, `skipIntroDismiss`,
//! `requestPlay`), chacun avec ce que le lecteur dit de lui à cet instant.

use std::time::Instant;

use gpui::Context;
use tentacle_client::{PlayerOverlay, WatchTogetherAnswer, WatchTogetherIntent, WtSessionView};
use tentacle_gpui_kit::engine;

use super::super::PlayerStage;
use super::COMMAND_ECHO;
use super::signals::{Facts, Signal};
use crate::contract::{PlayerNotice, PlayerPhase};
use crate::video::mpv::trace;

/// La salle que le moteur vient de dire, dans la trace du lecteur (jamais un nom ni un identifiant).
pub(super) fn trace_room(view: &WtSessionView) {
    trace::line("wt", || match &view.room {
        Some(room) => serde_json::json!({ "room": {
            "epoch": room.epoch, "item": room.item_id.is_some(), "paused": room.paused,
            "pos": room.position_ticks / 10_000_000.0, "at": room.state_at_server_time,
            "reason": room.pause_reason, "waiting": room.waiting_for_user_ids.len(),
            "barrier": room.barrier_id, "cause": room.wait_cause, "allReady": room.all_ready,
            "members": room.members.len(),
        } }),
        None => serde_json::json!({ "room": null }),
    });
}

impl PlayerStage {
    /// Un avis du lecteur : l'incrustation fermée par le système, un saut qui a atterri.
    pub(in crate::stage) fn on_player_notice(&mut self, notice: &PlayerNotice, cx: &mut Context<Self>) {
        match notice {
            PlayerNotice::PipClosed { restore } => self.on_pip_closed(*restore, cx),
            PlayerNotice::PipGrown => self.on_pip_grown(cx),
            PlayerNotice::SeekCompleted { position_seconds, .. } => self.wt_seeked(*position_seconds, cx),
            _ => {}
        }
    }

    /// Après chaque pas du lecteur, et à chaque battement du port : ce qu'il y a à signaler au moteur
    /// (`signals.rs`), chaque signal avec la position datée du lecteur à cet instant.
    pub(in crate::stage) fn watch_wt(&mut self, cx: &mut Context<Self>) {
        if !self.wt.mounted {
            return;
        }
        let Some(playing) = &self.playing else { return };
        let state = playing.player.read(cx).state();
        // Fini, en échec ou fermé : plus rien à signaler (la fin d'un film n'est pas un rechargement,
        // un échec se dit par `wt_fatal`).
        if !matches!(state.phase, PlayerPhase::Loading | PlayerPhase::Ready) {
            return;
        }
        let facts = Facts {
            media_ready: state.phase == PlayerPhase::Ready && state.started,
            buffering: state.buffering,
            seeking: state.seeking,
            paused: state.paused,
        };
        let reopening_at = state.position_seconds;
        for signal in self.wt.signals.step(facts, Instant::now()) {
            let snapshot = self.wt_snapshot(cx);
            trace::line(
                "wt",
                || serde_json::json!({ "signal": format!("{signal:?}"), "pos": snapshot.map(|s| s.position_seconds) }),
            );
            let intent = match signal {
                Signal::Buffering(buffering) => WatchTogetherIntent::PlayerBuffering {
                    buffering,
                    freeze_at_seconds: None,
                    snapshot,
                },
                // Le flux se rouvre : la salle se gèle où il va reprendre (la position dite à l'ouverture).
                Signal::Reloading => WatchTogetherIntent::PlayerBuffering {
                    buffering: true,
                    freeze_at_seconds: reopening_at,
                    snapshot,
                },
                Signal::PlayState { paused } => {
                    // Le lecteur qui se range à un ordre du moteur n'est pas un geste de l'utilisateur.
                    let echo = self
                        .wt
                        .commanded_pause
                        .take_if(|(ordered, at)| *ordered == paused && at.elapsed() < COMMAND_ECHO)
                        .is_some();
                    WatchTogetherIntent::PlayerPlayState { paused, echo, snapshot }
                }
            };
            self.wt_ask(intent, cx);
        }
    }

    /// Un saut a atterri : un geste de l'utilisateur, sauf s'il répondait à un ordre du moteur.
    pub(in crate::stage) fn wt_seeked(&mut self, seconds: f64, cx: &mut Context<Self>) {
        if !self.wt.mounted {
            return;
        }
        let explicit = !std::mem::take(&mut self.wt.commanded_seek);
        let snapshot = self.wt_snapshot(cx);
        trace::line("wt", || serde_json::json!({ "seeked": seconds, "explicit": explicit }));
        let intent = WatchTogetherIntent::PlayerSeeked {
            seconds,
            explicit,
            snapshot,
        };
        self.wt_ask(intent, cx);
    }

    /// L'échec est dit : la salle ne l'attend plus (`notifyFatalError`).
    pub(in crate::stage) fn wt_fatal(&mut self, cx: &mut Context<Self>) {
        if self.wt.mounted {
            self.wt_ask(WatchTogetherIntent::PlayerFatalError, cx);
        }
    }

    /// L'utilisateur refuse la suite ou un passage : les autres membres le voient refusé aussi.
    pub(in crate::stage) fn wt_dismissed(&mut self, overlay: &PlayerOverlay, cx: &mut Context<Self>) {
        if !self.wt.mounted || !self.on_group_item() {
            return;
        }
        let intent = match overlay {
            PlayerOverlay::NextCard { .. } | PlayerOverlay::NextButton { .. } => WatchTogetherIntent::AutoNextDismiss,
            PlayerOverlay::Skip { segment_type, .. } => WatchTogetherIntent::SkipIntroDismiss {
                segment_type: tentacle_core::playback::problems::wire_name(segment_type),
            },
            PlayerOverlay::None => return,
        };
        self.wt_ask(intent, cx);
    }

    /// Lecture demandée par l'utilisateur sur le titre du groupe : le moteur planifie une reprise
    /// commune ; s'il rend la main, le lecteur joue lui-même. Faux : rien à demander, jouer ici.
    pub(in crate::stage) fn wt_request_play(&mut self, cx: &mut Context<Self>) -> bool {
        if !self.wt.mounted || !self.on_group_item() {
            return false;
        }
        let snapshot = self.wt_snapshot(cx);
        let client = engine::client(cx);
        cx.spawn(async move |stage, cx| {
            let accepted = matches!(
                client.ask(WatchTogetherIntent::RequestPlay { snapshot }).await,
                Ok(WatchTogetherAnswer::RequestPlay(true))
            );
            if !accepted {
                let _ = stage.update(cx, |stage, cx| {
                    if let Some(playing) = &stage.playing {
                        playing.player.update(cx, |player, _| player.play());
                    }
                });
            }
        })
        .detach();
        true
    }
}
