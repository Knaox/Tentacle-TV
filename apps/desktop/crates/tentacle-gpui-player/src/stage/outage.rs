//! LA PANNE DE JELLYFIN à l'écran. Le moteur la suit (`playback::session::outage`) : il tait les erreurs, rouvre le flux
//! au retour, et dit quel message montrer. Ici, ce message : un avis parmi les autres (`kit::notice`), temporaire, son
//! compte à rebours suspendu au survol, puis il s'efface — la lecture continue sur sa réserve. Quand la panne DURE,
//! « ne répond toujours pas » est bloquant et propose « Réessayer ».
//! Le menu de débogage peut SIMULER une panne (`simulate_outage`) : jamais sur le serveur de Damien.

use std::time::{Duration, Instant};

use gpui::Context;
use tentacle_client::{JellyfinHealthState, OutageNoticeModel, PlaybackSessionIntent, PlayerGesture};
use tentacle_gpui_kit::notice::{Clock, Notice, Weight};
use tentacle_gpui_kit::{Icon, i18n};

use super::{PlayerStage, notices};

struct Shown {
    model: OutageNoticeModel,
    clock: Clock,
}

#[derive(Default)]
pub(super) struct OutageNoticeState {
    shown: Option<Shown>,
    /// L'occasion dont le compte est fini, ou chassée : le moteur ne l'a peut-être pas encore retirée.
    done: Option<String>,
}

impl OutageNoticeState {
    pub(super) fn clock(&mut self) -> Option<&mut Clock> {
        self.shown.as_mut().map(|shown| &mut shown.clock)
    }
}

impl PlayerStage {
    /// Menu de débogage : Jellyfin passe à `state` (« depuis » maintenant), comme une annonce du serveur.
    pub(crate) fn simulate_outage(&mut self, state: JellyfinHealthState, cx: &mut Context<Self>) {
        if let Some(playing) = &self.playing {
            playing.session.read(cx).tell_engine(
                |session| PlaybackSessionIntent::SimulateSessionHealth { session, state },
                cx,
            );
        }
    }

    /// Le moteur dit un message nouveau, ou n'en dit plus.
    pub(super) fn follow_outage(&mut self, cx: &mut Context<Self>) {
        let model = (self.playing.as_ref()).and_then(|playing| playing.session.read(cx).state.outage.clone());
        let notice = &mut self.outage;
        let model = model.filter(|model| notice.done.as_ref() != Some(&model.occasion));
        let known = notice.shown.as_ref().map(|shown| &shown.model.occasion);
        if known == model.as_ref().map(|model| &model.occasion) {
            return;
        }
        notice.shown = model.map(|model| Shown {
            clock: Clock::new(Duration::from_secs_f64(model.duration_ms / 1000.0), Instant::now()),
            model,
        });
        self.tick_notices(cx);
    }

    /// Son temps est écoulé, ou on l'a chassé.
    pub(super) fn finish_outage(&mut self, cx: &mut Context<Self>) {
        let Some(shown) = self.outage.shown.take() else { return };
        let occasion = shown.model.occasion;
        self.outage.done = Some(occasion.clone());
        let seen = PlayerGesture::OutageSeen {
            occasion: Some(occasion),
        };
        self.session_gesture(seen, cx);
    }

    pub(super) fn outage_notice(&self, cx: &Context<Self>) -> Option<Notice> {
        let shown = self.outage.shown.as_ref()?;
        let weight = if shown.model.long {
            Weight::Blocking
        } else {
            Weight::Info
        };
        let notice = Notice::new("player-jellyfin-outage", weight, Icon::HardDrives)
            .title(i18n::tr(shown.model.copy.title_key))
            .line(i18n::tr(shown.model.copy.hint_key))
            .close(notices::act(cx, Self::finish_outage));
        let notice = notices::timed(notice, &shown.clock, cx, |stage| stage.outage.clock());
        Some(if shown.model.long {
            notice.primary(
                i18n::tr("player:jellyfinOutage.retry"),
                notices::act(cx, |stage, cx| {
                    stage.finish_outage(cx);
                    stage.session_gesture(PlayerGesture::OutageRetry, cx);
                }),
            )
        } else {
            notice
        })
    }
}
