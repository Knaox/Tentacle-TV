//! La lecture BRANCHÉE sur la scène : la séance du moteur, la coquille de lecture, et ce que la scène écoute de
//! chacune.

use std::time::Instant;

use gpui::{AppContext, Context, Entity};
use tentacle_client::{Client, PlayerGesture};

use super::{PlayerStage, Playing, WatchTarget, end_rating, problem};
use crate::contract::PlayerNotice;
use crate::session::{Overlay, SessionNews, WatchSession};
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
        let session = cx.new(|cx| WatchSession::open(client, player.clone(), &target, cx));
        let overlay = cx.new(|cx| Overlay::new(session.clone(), cx));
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
                stage.follow_problem(cx);
                stage.follow_outage(cx);
                cx.notify();
            }),
            cx.observe(&overlay, |stage, overlay, cx| stage.on_overlay_changed(&overlay, cx)),
            cx.subscribe(&session, |stage, _, news: &SessionNews, cx| {
                stage.on_session_news(news, cx)
            }),
            // L'incrustation fermée ou agrandie par le système ; le reste de ses avis va au moteur (`session/tell.rs`).
            cx.subscribe(&player, |stage, _, notice: &PlayerNotice, cx| match notice {
                PlayerNotice::PipClosed { restore } => stage.on_pip_closed(*restore, cx),
                PlayerNotice::PipGrown => stage.on_pip_grown(cx),
                _ => {}
            }),
        ];
        self.playing = Some(Playing {
            target,
            player,
            session,
            overlay,
            _observers: observers,
        });
        self.problem = problem::ProblemState::default();
        self.end_rating = end_rating::EndRating::default();
    }

    /// Un geste de l'utilisateur, remis à la séance du moteur.
    pub(super) fn session_gesture(&self, gesture: PlayerGesture, cx: &gpui::App) {
        if let Some(playing) = &self.playing {
            playing.session.read(cx).gesture(gesture, cx);
        }
    }

    /// Ce que la séance dit une fois.
    fn on_session_news(&mut self, news: &SessionNews, cx: &mut Context<Self>) {
        match news {
            // La coquille l'écoute d'elle-même.
            SessionNews::Overlay(_) => {}
            SessionNews::Quality(notice) => self.show_quality_notice(notice.clone(), cx),
            SessionNews::Leave(to) => self.go_where(to.clone(), cx),
        }
    }
}
