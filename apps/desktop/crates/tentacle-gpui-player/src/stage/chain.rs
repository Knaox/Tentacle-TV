//! D'UN ÉPISODE AU SUIVANT : la dernière image de celui qui finit reste à l'écran, celle de l'épisode qui vient s'y
//! fond, son titre dessous — ni noir, ni page vide. Et sa lecture se prépare dès que la carte « À suivre » paraît.

use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{Context, FutureExt, RenderImage, SharedString};
use tentacle_client::PlayerOverlay;
use tentacle_gpui_kit::playback::evening;
use tentacle_gpui_kit::{device, images, route};

use super::PlayerStage;
use super::passage::STILL;
use crate::video::driver_lock;

/// Le plus long qu'on attende la dernière image. L'épisode quitté joue encore pendant ce temps : rien ne se fige.
const PATIENCE: Duration = Duration::from_millis(700);

/// L'image de l'épisode qui vient se lit, puis se fond sur la dernière du précédent (`veil.rs`).
const MELT: Duration = Duration::from_millis(100 + (super::veil::SHARPEN * 1000.0) as u64);

/// L'épisode qu'on enchaîne.
pub(super) struct Coming {
    pub item_id: String,
    pub title: Option<SharedString>,
    pub subtitle: Option<SharedString>,
    /// Ce qu'on voyait du voile des commandes.
    pub shaded: f32,
    /// La dernière image de l'épisode quitté.
    pub parting: Option<Arc<RenderImage>>,
}

impl PlayerStage {
    /// Va à cet épisode de la même série, sans quitter le lecteur.
    pub(super) fn chain_to(&mut self, item_id: String, cx: &mut Context<Self>) {
        route::prepare(&format!("/watch/{item_id}"), cx);
        let watch = self.playing.as_ref().and_then(|playing| {
            let session = playing.session.read(cx);
            session.watch.as_ref()?.as_ref().ok().cloned()
        });
        // Dans une soirée, le titre qui vient n'est pas de cette série ; sinon, son nom ne change pas, et la ligne
        // de l'épisode viendra avec lui.
        let evening = watch.as_ref().and_then(|watch| {
            [evening::after(&watch.item_id), evening::before(&watch.item_id)]
                .into_iter()
                .flatten()
                .find(|title| title.item_id == item_id)
        });
        let title = match evening {
            Some(title) => Some(title.series.unwrap_or(title.name)),
            None => watch.map(|watch| watch.title.clone()),
        };
        let mut coming = Coming {
            title: title.map(SharedString::from),
            subtitle: None,
            shaded: 0.0,
            parting: None,
            item_id,
        };
        let take = self
            .playing
            .as_ref()
            .map(|playing| playing.player.read(cx))
            .filter(|player| player.state().started && !device::reduced_motion())
            .and_then(|player| player.frame_aside());
        let Some(take) = take else {
            return self.go_to_coming(coming, cx);
        };
        let executor = cx.background_executor().clone();
        let still = executor.spawn(async move { take().map(|shot| shot.small(STILL)) });
        cx.spawn(async move |stage, cx| {
            let still = still.with_timeout(PATIENCE, &executor).await.ok().flatten();
            coming.parting =
                still.and_then(|(width, height, pixels)| images::render_image_from_bgra(width, height, pixels));
            let _ = stage.update(cx, |stage, cx| stage.go_to_coming(coming, cx));
        })
        .detach();
    }

    fn go_to_coming(&mut self, mut coming: Coming, cx: &mut Context<Self>) {
        coming.shaded = self.chrome.presence.level(Instant::now(), 0);
        let address = format!("/watch/{}", coming.item_id);
        self.coming = Some(coming);
        route::replace(address, cx);
    }

    /// L'épisode s'ouvre : ce qu'on en sait déjà, et l'image d'où l'on vient.
    pub(super) fn chain(&mut self, coming: Option<Coming>) {
        let Some(coming) = coming else { return };
        self.arrived.title = self.arrived.title.take().or(coming.title);
        self.arrived.subtitle = self.arrived.subtitle.take().or(coming.subtitle);
        self.passage.wait.shaded = coming.shaded;
        self.passage.parting = coming.parting;
        if self.passage.parting.is_some() {
            driver_lock::scene_moves_for(MELT);
        }
    }

    /// La carte « À suivre » est là : la lecture qu'elle propose se prépare, une fois.
    pub(super) fn prepare_next(&mut self, overlay: &PlayerOverlay, cx: &mut Context<Self>) {
        if !matches!(
            overlay,
            PlayerOverlay::NextCard { .. } | PlayerOverlay::NextButton { .. }
        ) {
            self.passage.next_prepared = false;
            return;
        }
        if std::mem::replace(&mut self.passage.next_prepared, true) {
            return;
        }
        let next = self.playing.as_ref().and_then(|playing| {
            let session = playing.session.read(cx);
            let watch = session.watch.as_ref()?.as_ref().ok()?;
            watch.next_episode.clone()
        });
        if let Some(next) = next {
            route::prepare(&format!("/watch/{}", next.item_id), cx);
        }
    }
}
