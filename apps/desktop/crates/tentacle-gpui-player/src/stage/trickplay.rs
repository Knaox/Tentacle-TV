//! La VIGNETTE de survol de la barre (`TrickplayPreview.tsx`) : la case d'une planche de Jellyfin,
//! choisie et adressée par le MOTEUR (`trickplayFrame`) pour l'instant visé.

use gpui::Context;
use tentacle_client::PlaybackTrickplayFrame;

use super::PlayerStage;
use crate::chrome::timeline::TrickFrame;
use crate::session::engine::trickplay_frame;
use crate::video::mpv::trace;

/// La largeur affichée d'une vignette (`TrickplayPreview` : 256 px).
const TRICK_WIDTH: f64 = 256.0;

impl PlayerStage {
    /// La vignette de l'instant survolé : une demande au moteur par seconde visée (le pointeur
    /// bouge plus vite que les vignettes) ; une réponse dépassée s'écarte.
    pub(super) fn ask_trickplay(&mut self, cx: &mut Context<Self>) {
        let Some(playing) = &self.playing else { return };
        let Some(fraction) = self.chrome.hover.or(self.chrome.scrub.map(|(fraction, _)| fraction)) else {
            return;
        };
        let session = playing.session.read(cx);
        let Some(Ok(watch)) = session.watch.clone() else { return };
        let Some(selection) = watch.trickplay.clone() else {
            if self.chrome.trick_second.is_none() {
                self.chrome.trick_second = Some(-1);
                trace::line("trick", || serde_json::json!({ "selection": null }));
            }
            return;
        };
        let duration = playing.player.read(cx).state().duration_seconds.unwrap_or(0.0);
        let second = (f64::from(fraction) * duration).floor() as i64;
        if self.chrome.trick_second == Some(second) {
            return;
        }
        self.chrome.trick_second = Some(second);
        let client = session.client();
        cx.spawn(async move |this, cx| {
            let frame = trickplay_frame(&client, &watch.item_id, selection, second as f64 * 1000.0).await;
            let _ = this.update(cx, |stage, cx| {
                if stage.chrome.trick_second != Some(second) {
                    return;
                }
                // Trace : la planche demandée (sans la requête, qui porte le jeton) et sa case.
                trace::line("trick", || match &frame {
                    Some(f) => serde_json::json!({
                        "second": second,
                        "sheet": f.url.split('?').next().unwrap_or(""),
                        "key": f.url.contains("api_key=") || f.url.contains("ApiKey="),
                        "cell": [f.x, f.y, f.width, f.height],
                        "size": [f.sheet_width, f.sheet_height],
                    }),
                    None => serde_json::json!({ "second": second, "frame": null }),
                });
                // La référence montre la case à 256 px de large, quelle que soit la planche.
                stage.chrome.trick_frame = frame.and_then(shown);
                cx.notify();
            });
        })
        .detach();
    }
}

/// La case telle que la référence la montre : 256 px de large, quelle que soit la planche.
pub(super) fn shown(frame: PlaybackTrickplayFrame) -> Option<TrickFrame> {
    if frame.width <= 0.0 {
        return None;
    }
    let scale = (TRICK_WIDTH / frame.width) as f32;
    Some(TrickFrame {
        url: frame.url,
        x: frame.x as f32 * scale,
        y: frame.y as f32 * scale,
        width: frame.width as f32 * scale,
        height: frame.height as f32 * scale,
        sheet_width: frame.sheet_width as f32 * scale,
        sheet_height: frame.sheet_height as f32 * scale,
    })
}
