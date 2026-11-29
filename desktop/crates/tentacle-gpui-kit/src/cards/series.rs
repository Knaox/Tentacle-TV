//! Ce qu'une carte sait de la REPRISE : un titre entamé, et pour une SÉRIE l'épisode que « Lire »
//! lance (`PosterTile` : demandé au survol, l'épisode entamé ou le premier non vu, sinon la fiche).
use gpui::Context;
use tentacle_client::WatchStatus;

use super::card::TitleCard;
use crate::engine;

impl TitleCard {
    /// La reprise : un titre entamé, pas fini ; une série dont un épisode est entamé.
    pub(super) fn resumes(&self) -> bool {
        if self.model.item.r#type == "Series" {
            return self.series_play.as_ref().is_some_and(|play| play.resume);
        }
        self.model.watch_status == WatchStatus::InProgress
    }

    /// L'état de visionnage d'une série, demandé au survol (une fois par carte).
    pub(super) fn ask_series_play(&mut self, cx: &mut Context<Self>) {
        if self.model.item.r#type != "Series" || self.series_play.is_some() {
            return;
        }
        let client = engine::client(cx);
        let series_id = self.model.item.id.clone();
        cx.spawn(async move |card, cx| {
            if let Some(play) = super::ask::series_play(&client, &series_id).await {
                let _ = card.update(cx, |card, cx| {
                    card.series_play = Some(play);
                    cx.notify();
                });
            }
        })
        .detach();
    }
}
