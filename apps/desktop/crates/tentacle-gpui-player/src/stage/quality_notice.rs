//! « QUALITÉ RÉDUITE » (`QualityDropNotice.tsx`) : quand la lecture sert moins que la source (réseau
//! trop lent, limite du serveur, conversion), un avis le dit (`kit::notice`), 6 s, suspendues au survol ; une fois par
//! baisse : la séance du moteur le décide. « Ne plus afficher » (un rappel du COMPTE) attend les préférences du compte : jamais proposé
//! ici, jamais masqué pour de bon.

use std::time::{Duration, Instant};

use gpui::Context;
use tentacle_client::QualityDropNoticeView;
use tentacle_gpui_kit::notice::{Clock, Notice, Weight};
use tentacle_gpui_kit::{Icon, i18n, t};

use super::{PlayerStage, notices};

/// L'avis à l'écran.
struct Shown {
    view: QualityDropNoticeView,
    clock: Clock,
}

#[derive(Default)]
pub(super) struct QualityNotice {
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
    /// Le moteur dit une baisse : une fois chacune.
    pub(super) fn show_quality_notice(&mut self, view: QualityDropNoticeView, cx: &mut Context<Self>) {
        crate::video::mpv::trace::line("quality", || serde_json::json!({ "drop": view.key }));
        let length = Duration::from_secs_f64(view.duration_ms / 1000.0);
        self.quality.shown = Some(Shown {
            view,
            clock: Clock::new(length, Instant::now()),
        });
        self.tick_notices(cx);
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
