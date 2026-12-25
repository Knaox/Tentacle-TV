//! La carte comme hôte de l'aperçu (`host.rs`) : son sujet (un titre Jellyfin, épisode compris, ou une clé TMDB), la
//! demande de son flux (ou la réponse gardée), la place où il se joue. Ce qu'un pas applique : `video.rs`.
use gpui::{Bounds, Context, Pixels};
use tentacle_client::{PreviewPlacement, TrailerPreviewOutcome};

use super::ask;
use super::drive::{Msg, PreviewDrive};
use super::host::PreviewHost;
use crate::cards::open::geometry;
use crate::cards::{TitleCard, Tween};
use crate::{engine, i18n};

impl TitleCard {
    /// Le titre dont la carte montre la bande-annonce : le sien, épisode compris (`subject.rs`).
    fn preview_item_id(&self) -> String {
        self.aims_at().unwrap_or_default()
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
        let outside = self.outside_title();
        cx.spawn(async move |_, cx| {
            // Hors bibliothèque, le serveur cherche par la clé TMDB du titre.
            let found = match outside {
                Some(title) => ask::title_stream(&client, title.tmdb_id, title.media_type, &lang, retries).await,
                None => ask::stream(&client, item_id.clone(), &lang, retries).await,
            };
            let outcome = found.unwrap_or(TrailerPreviewOutcome::Missing {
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

    /// La place de la bande-annonce (à chaque cycle : la carte a pu défiler).
    fn prepare_mini(&mut self, cx: &mut Context<Self>) {
        let in_place = self.plays_in_place(cx);
        let (width, height) = self.scene_size(cx);
        if let Some(anchor) = self.anchor.get() {
            let placement = self.placed(anchor, (width, height), in_place);
            let Some(drive) = self.preview.as_mut() else {
                return;
            };
            drive.placement = Some(placement);
            self.placed_anchor = Some(anchor);
            // Le flux a pu arriver AVANT la place (réponse préparée) : la vidéo attendait.
            super::video::mount_if_due(self, cx);
        }
    }

    /// La place de la bande-annonce : sur sa carte, ou posée au-dessus de sa grille.
    fn placed(&self, anchor: Bounds<Pixels>, (width, height): (f32, f32), in_place: bool) -> PreviewPlacement {
        let flat = |b: Bounds<Pixels>| [b.origin.x, b.origin.y, b.size.width, b.size.height].map(f32::from);
        let (left, top) = if in_place {
            (f32::from(anchor.origin.x), f32::from(anchor.origin.y))
        } else {
            // Une barre accrochée borne la page ; au-dessous de la carte, elle ne compte pas.
            let bar = self.ceiling.as_ref().and_then(|bar| bar.get());
            let bar = bar.filter(|bottom| *bottom < f32::from(anchor.bottom()));
            geometry::floating_place(
                flat(anchor),
                flat(self.page_area),
                (width, height),
                (self.grid_gap, bar),
            )
        };
        PreviewPlacement {
            left: left.into(),
            top: top.into(),
            width: width.into(),
            height: height.into(),
            video_height: height.into(),
            ..PreviewPlacement::default()
        }
    }
}

impl PreviewHost for TitleCard {
    fn preview_drive(&mut self) -> Option<&mut PreviewDrive> {
        self.preview.as_deref_mut()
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

    fn preview_asked(&self) -> bool {
        self.asked()
    }

    fn preview_stepped(&mut self) {
        self.sync_reveal();
    }

    fn preview_refused(&mut self) {
        self.engaged = false;
    }

    fn preview_lost_sight(&mut self, cx: &mut Context<Self>) {
        self.lost_sight(cx);
    }
}
