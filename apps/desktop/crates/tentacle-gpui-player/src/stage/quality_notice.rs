//! « QUALITÉ RÉDUITE » (`QualityDropNotice.tsx`) : quand la lecture sert moins que la source (réseau
//! trop lent, limite du serveur, conversion), un avis le dit (`kit::notice`), 6 s, suspendues au survol ;
//! une fois par baisse (le moteur décide : `quality_drop_notice_due`, les clés déjà dites lui sont
//! rendues). « Ne plus afficher » (un rappel du COMPTE) attend les préférences du compte : jamais proposé
//! ici, jamais masqué pour de bon.

use std::time::{Duration, Instant};

use gpui::Context;
use tentacle_client::{QualityDrop, QualityDropNoticeView};
use tentacle_gpui_kit::notice::{Clock, Notice, Weight};
use tentacle_gpui_kit::{Icon, i18n, t};

use super::{PlayerStage, notices};
use crate::session::auto_quality::drop_notice;

/// L'avis à l'écran.
struct Shown {
    view: QualityDropNoticeView,
    clock: Clock,
}

#[derive(Default)]
pub(super) struct QualityNotice {
    /// La baisse déjà soumise au moteur (une demande par baisse).
    asked: Option<QualityDrop>,
    /// Les clés déjà dites dans ce lancement (`shown` du moteur).
    said: Vec<String>,
    shown: Option<Shown>,
}

impl QualityNotice {
    pub(super) fn clock(&mut self) -> Option<&mut Clock> {
        self.shown.as_mut().map(|shown| &mut shown.clock)
    }

    pub(super) fn finish(&mut self) {
        self.shown = None;
    }
}

impl PlayerStage {
    /// Après chaque changement de la séance ou du lecteur : une baisse nouvelle est soumise au moteur.
    pub(super) fn check_quality_drop(&mut self, cx: &mut Context<Self>) {
        let Some(playing) = &self.playing else { return };
        let drop = playing.session.read(cx).drop;
        let started = playing.player.read(cx).state().started;
        let Some(drop) = drop.filter(|_| started) else {
            return;
        };
        if self.quality.asked == Some(drop) {
            return;
        }
        self.quality.asked = Some(drop);
        crate::video::mpv::trace::line("quality", || serde_json::json!({ "drop": format!("{drop:?}") }));
        let client = playing.session.read(cx).client();
        let said = self.quality.said.clone();
        let locale = i18n::current_lang().code();
        cx.spawn(async move |stage, cx| {
            let Some(view) = drop_notice(&client, Some(drop), true, said, locale).await else {
                return;
            };
            let _ = stage.update(cx, |stage, cx| {
                stage.quality.said.push(view.key.clone());
                let length = Duration::from_secs_f64(view.duration_ms / 1000.0);
                stage.quality.shown = Some(Shown {
                    view,
                    clock: Clock::new(length, Instant::now()),
                });
                stage.tick_notices(cx);
            });
        })
        .detach();
    }

    /// La lecture se ferme : plus d'avis, et la prochaine baisse sera soumise à nouveau.
    pub(super) fn reset_quality_notice(&mut self) {
        self.quality.asked = None;
        self.quality.shown = None;
    }

    pub(super) fn quality_notice(&self, cx: &Context<Self>) -> Option<Notice> {
        let shown = self.quality.shown.as_ref()?;
        let text = &shown.view.text;
        let values: Vec<(&str, String)> = (text.values.iter())
            .map(|(key, value)| (key, value.to_owned()))
            .collect();
        let notice = Notice::new("player-quality-drop", Weight::Info, Icon::Gauge)
            .title(t!("player:qualityDropTitle"))
            .line(i18n::tr_with(&text.key, &values))
            .close(notices::act(cx, |stage, _| stage.quality.finish()));
        Some(notices::timed(notice, &shown.clock, cx, |stage| stage.quality.clock()))
    }
}
