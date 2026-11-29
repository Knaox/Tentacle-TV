//! Ce que la carte APPLIQUE d'un pas de la machine : demander le flux (ou reprendre une réponse
//! gardée), le bandeau et la place de la mini-carte, monter ou rendre la vidéo, montrer ou
//! ranger la mini-carte. Rien n'est décidé ici : le pas dit quoi faire.
use gpui::{Bounds, Context, Corners, Pixels, px, size};
use tentacle_client::{
    PreviewFailure, PreviewPhase, PreviewRect, PreviewShape, PreviewStep, PreviewTiming, PreviewViewport,
    TrailerPreviewOutcome,
};

use super::ask;
use super::drive::Msg;
use super::motion::{ENTER, EXIT};
use super::port::{self, VideoEvent, VideoRequest};
use crate::cards::{CardShape, TitleCard};
use crate::{engine, i18n, theme};

fn rect_of(bounds: Bounds<Pixels>) -> PreviewRect {
    PreviewRect {
        left: f64::from(f32::from(bounds.origin.x)),
        top: f64::from(f32::from(bounds.origin.y)),
        width: f64::from(f32::from(bounds.size.width)),
        height: f64::from(f32::from(bounds.size.height)),
    }
}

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
                    // La mini-carte reste sous la bande de titre et la barre du haut.
                    safe_top: f64::from(f32::from(theme::BAND_HEIGHT + theme::TOPNAV_HEIGHT)),
                };
                let placement = ask::place(&client, rect_of(anchor), shape, frame).await;
                let _ = card.update(cx, |card, cx| {
                    if let Some(drive) = card.preview.as_mut() {
                        drive.placement = placement;
                        card.placed_anchor = Some(anchor);
                        // Le flux a pu arriver AVANT la place (réponse préparée) : la vidéo attendait.
                        card.mount_if_due(cx);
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

    /// Monte la vidéo du cycle (son flux est connu) au cadre FINAL de la mini-carte : le moteur
    /// donne d'abord le flux de DÉPART pour ce cadre (le niveau lu d'avance par le serveur), puis
    /// le lecteur l'ouvre — sauf si l'aperçu a été rendu entre-temps.
    fn mount_preview_video(&mut self, timing: &PreviewTiming, cx: &mut Context<Self>) {
        let Some(drive) = self.preview.as_mut() else {
            return;
        };
        let cycle = drive.state.cycle;
        let (Some((of, stream, headers, heights)), Some(placement), Some(window)) =
            (drive.stream.clone(), drive.placement.clone(), drive.window)
        else {
            return;
        };
        if of != cycle || port::port(cx).is_none() {
            return;
        }
        drive.loaded = Some(cycle);
        drive.video_since = None;
        let scale = window.update(cx, |_, window, _| window.scale_factor()).unwrap_or(2.0);
        let request = VideoRequest {
            url: String::new(),
            headers: headers.into_iter().map(|header| (header.name, header.value)).collect(),
            start_seconds: timing.start_offset_s,
            muted: drive.muted,
            volume: super::sound::volume(cx),
            size: size(px(placement.width as f32), px(placement.video_height as f32)),
            corners: Corners {
                top_left: theme::RADIUS_LG,
                top_right: theme::RADIUS_LG,
                bottom_left: px(0.0),
                bottom_right: px(0.0),
            },
        };
        let frame = (placement.width, placement.video_height);
        let client = engine::client(cx);
        let key = self.model.key.clone();
        cx.spawn(async move |card, cx| {
            let start = ask::start(&client, stream, heights, frame, f64::from(scale)).await;
            // `…/hls/<vidéo>/master-720.m3u8` : la vidéo et le niveau, sans le jeton.
            let path = start.url.split('?').next().unwrap_or("").to_owned();
            let shown = path.rsplit('/').take(2).collect::<Vec<_>>().join(" ← ");
            super::trace::line(&key, || format!("lecteur : {shown}"));
            let _ = card.update(cx, |card, cx| {
                card.open_preview_video(
                    cycle,
                    VideoRequest {
                        url: start.url,
                        ..request
                    },
                    cx,
                );
            });
        })
        .detach();
    }

    /// Ouvre la vidéo au lecteur, si le cycle l'attend toujours.
    fn open_preview_video(&mut self, cycle: f64, request: VideoRequest, cx: &mut Context<Self>) {
        let Some(drive) = self.preview.as_mut() else {
            return;
        };
        let (Some(window), Some(port)) = (drive.window, port::port(cx)) else {
            return;
        };
        if drive.loaded != Some(cycle) || drive.state.cycle != cycle || drive.ticket.is_some() {
            return;
        }
        let inbox = drive.inbox.clone();
        let card = cx.entity().downgrade();
        let key = self.model.key.clone();
        let on_event = Box::new(move |event, cx: &mut gpui::App| {
            super::trace::line(&key, || format!("vidéo : {event:?}"));
            if event == VideoEvent::Unseen {
                let _ = card.update(cx, |card, cx| card.lost_sight(cx));
                return;
            }
            let _ = inbox.try_send(Msg::Video(event));
        });
        let ticket = window
            .update(cx, |_, window, cx| port.request(request, on_event, window, cx))
            .ok();
        if let Some(drive) = self.preview.as_mut() {
            drive.ticket = ticket;
            drive.held = false;
        }
    }

    /// Le pas courant veut la vidéo montée et elle ne l'est pas encore : on la monte.
    fn mount_if_due(&mut self, cx: &mut Context<Self>) {
        let Some(drive) = self.preview.as_ref() else {
            return;
        };
        let due = drive.step.as_ref().is_some_and(|step| step.mounted) && drive.loaded != Some(drive.state.cycle);
        if let (true, Some(timing)) = (due, drive.timing) {
            self.mount_preview_video(&timing, cx);
        }
    }

    fn release_preview_video(&mut self, cx: &mut Context<Self>) {
        let Some(drive) = self.preview.as_mut() else {
            return;
        };
        drive.loaded = None;
        drive.video_since = None;
        if let (Some(ticket), Some(port)) = (drive.ticket.take(), port::port(cx)) {
            port.release(ticket, cx);
        }
    }

    /// Le pas suivant de la machine : ce qu'il demande, tout de suite.
    pub(crate) fn apply_preview_step(
        &mut self,
        step: PreviewStep,
        timing: &PreviewTiming,
        at: f64,
        cx: &mut Context<Self>,
    ) {
        let Some(drive) = self.preview.as_mut() else {
            return;
        };
        let state = step.state.clone();
        drive.state = state.clone();
        drive.timing = Some(*timing);
        let wants = state.phase == PreviewPhase::Fetching && state.retry_at.is_none();
        let fresh = wants && drive.fetched != Some((state.cycle, state.attempt));
        if fresh {
            drive.fetched = Some((state.cycle, state.attempt));
        }
        let loaded = drive.loaded;
        if fresh {
            // Le lecteur se préchauffe pendant que le serveur cherche le flux.
            if let Some(port) = port::port(cx) {
                port.warm(cx);
            }
            self.prepare_mini(cx);
            self.fetch_preview_stream(state.cycle, state.retries, at, cx);
        }
        if state.failure == Some(PreviewFailure::Video) {
            // La vidéo a lâché ici : la réponse qui la désignait n'est plus crue de sitôt.
            let item_id = self.preview_item_id();
            self.shared.update(cx, |shared, _| {
                shared.forget_preview_answer(&item_id, at + timing.failure_memory_ms);
            });
        }
        if step.mounted && loaded != Some(state.cycle) {
            self.mount_preview_video(timing, cx);
        } else if !step.mounted && loaded.is_some() {
            self.release_preview_video(cx);
        }
        let shown = step.visible;
        // La vidéo prête mais pas encore montrée est TENUE sur sa première image (`hold`) : elle
        // part de là, à la révélation, au lieu d'avoir déjà joué derrière.
        let hold = !shown;
        if let (Some(drive), Some(port)) = (self.preview.as_mut(), port::port(cx))
            && let Some(ticket) = drive.ticket
            && drive.video_since.is_some()
            && drive.held != hold
        {
            drive.held = hold;
            port.set_paused(ticket, hold, cx);
        }
        let (target, duration) = if shown { (1.0, ENTER) } else { (0.0, EXIT) };
        self.mini.go(target, duration, theme::ease_out());
        if let Some(drive) = self.preview.as_mut() {
            drive.step = Some(step);
        }
        self.sync_reveal();
        cx.notify();
    }
}
