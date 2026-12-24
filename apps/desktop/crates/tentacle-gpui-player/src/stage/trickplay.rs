//! La VIGNETTE de survol de la barre (`TrickplayPreview.tsx`) : la case d'une planche de Jellyfin,
//! choisie et adressée par le MOTEUR (`trickplayFrame`) pour l'instant visé.

use std::sync::atomic::{AtomicU32, Ordering};

use gpui::Context;
use tentacle_client::PlaybackTrickplayFrame;

use super::PlayerStage;
use crate::chrome::peek::TrickFrame;
use crate::session::engine::trickplay_frame;
use crate::video::mpv::trace;

/// La largeur affichée d'une vignette : celle de la bulle.
const TRICK_WIDTH: f64 = crate::chrome::peek::WIDTH as f64;

/// L'échelle de la fenêtre du lecteur (bits d'un `f32`), relevée à chaque rendu de la scène.
static WINDOW_SCALE: AtomicU32 = AtomicU32::new(0);

pub(super) fn note_window_scale(scale: f32) {
    WINDOW_SCALE.store(scale.to_bits(), Ordering::Relaxed);
}

/// L'échelle de la fenêtre du lecteur ; 1 tant qu'elle n'a rien dessiné.
pub(super) fn window_scale() -> f32 {
    let scale = f32::from_bits(WINDOW_SCALE.load(Ordering::Relaxed));
    if scale > 0.0 { scale } else { 1.0 }
}

/// La part de la taille AFFICHÉE à laquelle une planche se décode. Le cache des images décode à la
/// taille affichée × l'échelle de la fenêtre : à l'échelle 2 (Retina ; un écran 4K sous Linux ou
/// Windows), une planche de 10 × 10 cases de 240 points ferait 4 800 × 2 700 pixels — 52 Mio, et
/// plus que sa source (3 200 × 1 800). À mi-taille : 2 400 × 1 350, 13 Mio, une case de 240 pixels.
/// macOS garde sa mi-taille à toute échelle (le choix de H-24, non éprouvé autrement).
pub(super) fn decode_factor(scale: f32) -> f32 {
    if ALWAYS_HALF || scale >= 1.5 { 0.5 } else { 1.0 }
}

/// macOS : la mi-taille à toute échelle (une constante : `cfg!` vaut un littéral, que l'on ne
/// laisse pas dans une condition).
const ALWAYS_HALF: bool = cfg!(target_os = "macos");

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
                stage.chrome.trick_frame = frame.and_then(shown);
                cx.notify();
            });
        })
        .detach();
    }
}

/// La case telle qu'elle se montre : à la largeur de la bulle, quelle que soit la planche.
pub(super) fn shown(frame: PlaybackTrickplayFrame) -> Option<TrickFrame> {
    if frame.width <= 0.0 {
        return None;
    }
    let scale = (TRICK_WIDTH / frame.width) as f32;
    let window_scale = f32::from_bits(WINDOW_SCALE.load(Ordering::Relaxed));
    Some(TrickFrame {
        decode: decode_factor(window_scale),
        url: frame.url,
        x: frame.x as f32 * scale,
        y: frame.y as f32 * scale,
        width: frame.width as f32 * scale,
        height: frame.height as f32 * scale,
        sheet_width: frame.sheet_width as f32 * scale,
        sheet_height: frame.sheet_height as f32 * scale,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sheet_never_decodes_above_what_the_thumbnail_shows() {
        // Échelle 2 : mi-taille (une case de 240 points × 0,5 × 2 = 240 pixels).
        assert!((decode_factor(2.0) - 0.5).abs() < f32::EPSILON);
        assert!((decode_factor(1.5) - 0.5).abs() < f32::EPSILON);
        // Échelle 1 hors macOS : à sa taille, sinon la vignette serait floue.
        if !cfg!(target_os = "macos") {
            assert!((decode_factor(1.0) - 1.0).abs() < f32::EPSILON);
        }
    }
}
