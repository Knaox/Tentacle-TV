//! La carte de BIBLIOTHÈQUE comme hôte de l'aperçu (`host.rs`) : son sujet (le titre, épisode
//! compris), la demande de son flux (ou la réponse gardée), son bandeau et la place de sa
//! mini-carte. Ce qu'un pas applique est commun à tout hôte (`video.rs`).
use gpui::Context;
use tentacle_client::{PreviewShape, PreviewViewport, TrailerPreviewOutcome};

use super::ask;
use super::drive::{Msg, PreviewDrive};
use super::host::PreviewHost;
use super::video::rect_of;
use crate::cards::{CardShape, TitleCard, Tween};
use crate::{engine, i18n, theme};

impl TitleCard {
    /// Le titre dont la carte montre la bande-annonce : le sien, épisode compris (`subject.rs`).
    fn preview_item_id(&self) -> String {
        super::subject::of_card(&self.model).unwrap_or_default()
    }

    /// Le flux demandé au moteur — ou la réponse gardée tant qu'elle vaut —, rendu au pilote.
    fn fetch_preview_stream(&mut self, cycle: f64, retries: f64, at: f64, cx: &mut Context<Self>) {
        let item_id = self.preview_item_id();
        let Some(inbox) = self.preview.as_ref().map(|drive| drive.inbox.clone()) else {
            return;
        };
        if let Some(outcome) = self.shared.read(cx).kept_preview_answer(&item_id, at) {
            super::trace::line(&item_id, || "flux : réponse gardée".to_owned());
            let _ = inbox.try_send(Msg::Answer(cycle, outcome));
            return;
        }
        let client = engine::client(cx);
        let lang = i18n::current_lang().code().to_owned();
        let shared = self.shared.downgrade();
        cx.spawn(async move |_, cx| {
            let outcome =
                ask::stream(&client, item_id.clone(), &lang, retries)
                    .await
                    .unwrap_or(TrailerPreviewOutcome::Missing {
                        reason: tentacle_client::PreviewMissReason::NoTrailer,
                        retry_in_ms: None,
                        ttl_ms: 0.0,
                    });
            let ttl = match &outcome {
                TrailerPreviewOutcome::Found { ttl_ms, .. } | TrailerPreviewOutcome::Missing { ttl_ms, .. } => *ttl_ms,
            };
            if ttl > 0.0 {
                let kept = outcome.clone();
                let _ = shared.update(cx, |shared, _| shared.keep_preview_answer(item_id, kept, at + ttl));
            }
            let _ = inbox.try_send(Msg::Answer(cycle, outcome));
        })
        .detach();
    }

    /// Le bandeau (une fois par carte) et la place de la mini-carte (à chaque cycle : la carte a
    /// pu défiler), demandés au moteur.
    fn prepare_mini(&mut self, cx: &mut Context<Self>) {
        let item_id = self.model.item.id.clone();
        let anchor = self.anchor.get();
        let viewport = self.viewport;
        let shape = match self.shape {
            CardShape::Poster => PreviewShape::Poster,
            CardShape::Landscape => PreviewShape::Landscape,
        };
        let Some(drive) = self.preview.as_mut() else {
            return;
        };
        let wants_panel = !std::mem::replace(&mut drive.asked_panel, true);
        let client = engine::client(cx);
        cx.spawn(async move |card, cx| {
            if let Some(anchor) = anchor {
                let frame = PreviewViewport {
                    width: f64::from(f32::from(viewport.width)),
                    height: f64::from(f32::from(viewport.height)),
                    // La mini-carte reste sous le bouton de retour, en haut de la page.
                    safe_top: f64::from(f32::from(crate::page::place().top + theme::TOPNAV_HEIGHT)),
                };
                let placement = super::video::in_window(ask::place(&client, rect_of(anchor), shape, frame).await);
                let _ = card.update(cx, |card, cx| {
                    if let Some(drive) = card.preview.as_mut() {
                        drive.placement = placement;
                        card.placed_anchor = Some(anchor);
                        // Le flux a pu arriver AVANT la place (réponse préparée) : la vidéo attendait.
                        super::video::mount_if_due(card, cx);
                        cx.notify();
                    }
                });
            }
            if wants_panel {
                let panel = ask::panel(&client, item_id).await;
                let _ = card.update(cx, |card, cx| {
                    if let Some(drive) = card.preview.as_mut() {
                        drive.panel = panel;
                        cx.notify();
                    }
                });
            }
        })
        .detach();
    }
}

impl PreviewHost for TitleCard {
    fn preview_drive(&mut self) -> Option<&mut PreviewDrive> {
        self.preview.as_mut()
    }

    fn preview_key(&self) -> String {
        self.model.key.clone()
    }

    fn preview_subject(&self) -> String {
        self.preview_item_id()
    }

    fn fetch_preview(&mut self, cycle: f64, retries: f64, at: f64, cx: &mut Context<Self>) {
        self.fetch_preview_stream(cycle, retries, at, cx);
    }

    fn prepare_preview(&mut self, cx: &mut Context<Self>) {
        self.prepare_mini(cx);
    }

    fn preview_mini(&mut self) -> &mut Tween {
        &mut self.mini
    }

    fn preview_stepped(&mut self) {
        self.sync_reveal();
    }

    fn preview_lost_sight(&mut self, cx: &mut Context<Self>) {
        self.lost_sight(cx);
    }
}
