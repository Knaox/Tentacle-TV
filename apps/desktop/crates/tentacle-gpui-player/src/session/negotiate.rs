//! NÉGOCIER le flux d'un titre, l'ouvrir dans le lecteur — à l'ouverture, à chaque changement de qualité, de
//! piste incrustée ou de version, après une coupure.

use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use gpui::{AsyncApp, Context, FutureExt, RenderImage, WeakEntity};
use tentacle_client::PlaybackReportsIntent;
use tentacle_gpui_kit::images;

use super::ahead::Groundwork;
use super::auto_quality::{auto_cap, drop_of};
use super::engine::{OpenRequest, open, quality_ladder, report, tracking_props};
use super::native_tracks::{image_subtitle, open_tracks};
use super::opening::{Opening, lighten_resume, load_request, step};
use super::watch::WatchSession;

/// Le plus long qu'on attende la dernière image : au-delà, on rouvre sans elle.
const STILL_WAIT: Duration = Duration::from_millis(160);
/// Sa largeur, en pixels.
const STILL_WIDTH: usize = 1920;

/// L'image du film à cet instant, prise d'un autre fil ; rien si aucune n'a encore été montrée.
async fn last_frame(session: &WeakEntity<WatchSession>, cx: &mut AsyncApp) -> Option<Arc<RenderImage>> {
    let take = session.update(cx, |session, cx| {
        let player = session.player.read(cx);
        player.state().started.then(|| player.frame_aside()).flatten()
    });
    let take = take.ok().flatten()?;
    let executor = cx.background_executor().clone();
    let shot = executor.spawn(async move { take().map(|shot| shot.small(STILL_WIDTH)) });
    let (width, height, pixels) = shot.with_timeout(STILL_WAIT, &executor).await.ok().flatten()?;
    images::render_image_from_bgra(width, height, pixels)
}

impl WatchSession {
    /// Négocie (ou renégocie) le flux à partir de `start` secondes, puis le passe au lecteur ; la
    /// lecture d'avant est arrêtée côté Jellyfin.
    pub fn reopen(&mut self, start: f64, cx: &mut Context<Self>) {
        self.reopen_with(start, None, cx);
    }

    /// La même chose, avec ce qui a déjà été demandé d'avance (`ahead`) : ce qui vaut encore pour CETTE
    /// ouverture n'est pas redemandé.
    pub(super) fn reopen_with(&mut self, start: f64, ahead: Option<Rc<Groundwork>>, cx: &mut Context<Self>) {
        let Some(Ok(watch)) = self.watch.clone().filter(|_| self.local.is_none()) else {
            return;
        };
        let client = self.client.clone();
        let (auto, manual_tier, audio_index, subtitle) = (self.auto, self.tier, self.audio, self.subtitle);
        let version = self.version.clone().or_else(|| watch.media_source_id.clone());
        let renegotiation = matches!(self.opening, Opening::Ready);
        self.negotiation += 1;
        let negotiation = self.negotiation;
        self.opening = Opening::Pending;
        cx.notify();
        cx.spawn(async move |this, cx| {
            if renegotiation {
                report(&client, PlaybackReportsIntent::ReportStop).await;
            }
            // « Auto » : le plafond d'après le débit mesuré pour CE titre, pris à l'ouverture —
            // jamais recalculé en lecture continue.
            let cap = match &ahead {
                Some(work) => work.cap,
                None if auto => auto_cap(&client, &watch.item_id, &watch.item).await,
                None => None,
            };
            step("cap");
            let request = OpenRequest {
                item_id: watch.item_id.clone(),
                media_source_id: version,
                audio_index,
                // Une IMAGE entre dans la négociation : Jellyfin la laisse au lecteur en lecture
                // directe, l'incruste s'il transcode.
                subtitle_index: image_subtitle(&watch, subtitle),
                start_seconds: start,
                tier: match cap {
                    Some(cap) => cap.preset.bitrate.map(|bitrate| (bitrate, cap.preset.height)),
                    None => manual_tier,
                },
            };
            let ahead = ahead.filter(|work| work.request == request);
            let outcome = match &ahead {
                Some(work) => Ok(Ok(work.opening.clone())),
                None => open(&client, tentacle_client::PlaybackProfileRequest::Mpv, &request).await,
            };
            let opening = match outcome {
                Ok(Ok(opening)) => opening,
                refused => {
                    let _ = this.update(cx, |session, cx| {
                        if session.negotiation == negotiation {
                            session.cap = cap;
                            session.opening = match refused {
                                Ok(Err(failure)) => Opening::Refused(failure),
                                Err(code) => Opening::Failed(code),
                                Ok(Ok(_)) => Opening::Pending,
                            };
                            cx.notify();
                        }
                    });
                    return;
                }
            };
            step("negotiated");
            let playback = Box::new(tracking_props(&opening, &watch.item_id, request.audio_index));
            report(&client, PlaybackReportsIntent::ReportPlayback { playback }).await;
            step("reported");
            let tracks = match ahead {
                Some(work) => work.tracks.clone(),
                None => open_tracks(&client, &watch, opening.is_direct_play, audio_index, subtitle).await,
            };
            step("tracks");
            let direct = opening.is_direct_play;
            // Le même titre se rouvre : sa dernière image reste à l'écran jusqu'à la première du nouveau flux.
            let held = if renegotiation {
                last_frame(&this, cx).await
            } else {
                None
            };
            let passed = this.update(cx, |session, cx| {
                if session.negotiation != negotiation || session.closed {
                    return false;
                }
                let mut load = load_request(&watch, &opening, start, tracks.as_ref());
                load.start_paused = std::mem::take(&mut session.join_paused);
                session.backoff_after = lighten_resume(&mut load, session.in_group);
                session.prepared = !direct;
                session.held = held;
                session.player.update(cx, |player, cx| player.load(load, cx));
                if direct {
                    session.settle_tracks(watch.clone(), audio_index, subtitle, cx);
                }
                true
            });
            if !matches!(passed, Ok(true)) {
                return;
            }
            let presets = quality_ladder(&client, &opening.media_source).await;
            let drop = drop_of(&client, auto, cap, &watch.item, &opening).await;
            let _ = this.update(cx, |session, cx| {
                if session.negotiation == negotiation {
                    session.cap = cap;
                    session.stream = Some(Rc::new(opening));
                    session.opening = Opening::Ready;
                    session.ladder = presets;
                    session.drop = drop;
                    cx.notify();
                }
            });
        })
        .detach();
    }
}
