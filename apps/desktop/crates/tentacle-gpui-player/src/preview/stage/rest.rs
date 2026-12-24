//! Le lecteur d'aperçu au REPOS : le cœur rendu après un temps sans aperçu, les images quittant l'atlas ; et ce qu'un
//! banc en lit.
use std::sync::atomic::Ordering;
use std::time::Duration;

use gpui::Context;

use super::{IDLE, PreviewPlayer};
use crate::preview::render::FrameSource;
use crate::preview::types::PreviewStats;

impl PreviewPlayer {
    fn idle_delay() -> Duration {
        crate::hooks::bench_var("TENTACLE_PREVIEW_IDLE_MS")
            .and_then(|v| v.to_str().and_then(|s| s.parse().ok()))
            .map(Duration::from_millis)
            .unwrap_or(IDLE)
    }

    pub(super) fn arm_idle(&mut self, cx: &mut Context<Self>) {
        self.idle_epoch += 1;
        let epoch = self.idle_epoch;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Self::idle_delay()).await;
            let _ = this.update(cx, |player, _| {
                if player.idle_epoch == epoch && player.owner.is_none() {
                    player.teardown();
                }
            });
        })
        .detach();
    }

    /// Le fil de rendu (il rend son contexte), PUIS le cœur — hors du fil de l'interface.
    pub(super) fn teardown(&mut self) {
        self.generation += 1;
        let (frames, core) = (self.frames.take(), self.core.take());
        let _ = std::thread::Builder::new()
            .name("preview-teardown".into())
            .spawn(move || {
                drop(frames);
                drop(core);
            });
    }

    /// Les images quittent l'atlas de GPUI (sinon elles y restent jusqu'à la fin de la fenêtre).
    pub(in crate::preview) fn clear_images(&mut self, cx: &mut Context<Self>) {
        for image in [self.current.take(), self.previous.take()].into_iter().flatten() {
            cx.drop_image(image, None);
        }
    }

    /// Bancs : une propriété du cœur d'aperçu lue telle quelle, ou posée en direct — jamais dans l'app.
    pub fn mpv_property(&self, name: &str) -> Option<String> {
        self.core.as_ref().and_then(|core| core.get_string(name))
    }

    pub fn mpv_set(&self, name: &str, value: &str) {
        if let Some(core) = &self.core {
            core.set(name, value);
        }
    }

    pub fn stats(&self) -> PreviewStats {
        PreviewStats {
            cores_created: self.cores_created,
            rendered: self.frames.as_ref().map(FrameSource::rendered).unwrap_or(0),
            received: self.received,
            painted: self.painted.load(Ordering::Relaxed),
            alive: self.core.is_some(),
        }
    }
}
