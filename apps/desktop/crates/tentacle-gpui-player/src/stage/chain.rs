//! D'UN ÉPISODE AU SUIVANT : la dernière image de celui qui finit reste à l'écran, celle de l'épisode qui vient s'y
//! fond, son titre dessous — ni noir, ni page vide. Et sa lecture se prépare dès que la carte « À suivre » paraît.

use std::sync::Arc;
use std::time::Duration;

use gpui::{Context, FutureExt, RenderImage, SharedString};
use tentacle_client::PlayerOverlay;
use tentacle_gpui_kit::playback::evening;
use tentacle_gpui_kit::{device, images, route};

use super::PlayerStage;
use super::passage::STILL;

/// Le plus long qu'on attende la dernière image. L'épisode quitté joue encore pendant ce temps : rien ne se fige.
const PATIENCE: Duration = Duration::from_millis(320);

/// L'épisode qu'on enchaîne.
pub(super) struct Coming {
    pub item_id: String,
    pub title: Option<SharedString>,
    pub subtitle: Option<SharedString>,
    /// Son image, petite : celle de la carte « À suivre ».
    pub image: Option<String>,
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
        let near = watch.as_ref().and_then(|watch| {
            let sides = [&watch.next_episode, &watch.previous_episode];
            let there = sides.into_iter().flatten().find(|side| side.item_id == item_id)?;
            there.image_url.clone()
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
        self.warm_coming(near.as_deref(), cx);
        let mut coming = Coming {
            title: title.map(SharedString::from),
            subtitle: None,
            image: near,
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

    fn go_to_coming(&mut self, coming: Coming, cx: &mut Context<Self>) {
        let address = format!("/watch/{}", coming.item_id);
        self.coming = Some(coming);
        route::replace(address, cx);
    }

    /// L'épisode s'ouvre : ce qu'on en sait déjà, et l'image d'où l'on vient.
    pub(super) fn chain(&mut self, coming: Option<Coming>) {
        let Some(coming) = coming else { return };
        self.arrived.title = self.arrived.title.take().or(coming.title);
        self.arrived.subtitle = self.arrived.subtitle.take().or(coming.subtitle);
        self.arrived.image = self.arrived.image.take().or(coming.image);
        self.passage.parting = coming.parting;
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
            self.warm_coming(next.image_url.as_deref(), cx);
        }
    }

    /// Son image se décode pendant que celui-ci joue encore.
    fn warm_coming(&self, image: Option<&str>, cx: &mut Context<Self>) {
        let (area, scale) = self.passage.canvas();
        if let Some(url) = image.filter(|_| scale > 0.0) {
            images::warm_at(url, area, scale, cx);
        }
    }
}
