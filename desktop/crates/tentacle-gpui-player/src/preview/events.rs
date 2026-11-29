//! Ce que mpv et le fil de rendu disent au lecteur d'aperçu, traduit en avis pour la carte.

use std::sync::Arc;

use gpui::{Context, RenderImage};
use image::{Frame, RgbaImage};
use smallvec::SmallVec;

use crate::video::mpv::{EndReason, MpvEvent, Node};

use super::stage::PreviewPlayer;
use super::types::{PreviewEvent, PreviewLoaded};

impl PreviewPlayer {
    pub(super) fn on_event(&mut self, generation: u64, event: MpvEvent, cx: &mut Context<Self>) {
        if generation != self.generation {
            return;
        }
        if matches!(event, MpvEvent::Shutdown) {
            self.frames = None;
            self.core = None;
            return;
        }
        let Some(owner) = self.owner.as_mut() else { return };
        let ticket = owner.ticket;
        match event {
            // mpv a pris NOTRE `loadfile` : ce qui suit concerne cette source, plus la précédente.
            MpvEvent::Reply { id, error } if id == ticket.0 => {
                if error < 0 {
                    cx.emit(PreviewEvent::Failed { ticket });
                } else {
                    owner.accepted = true;
                }
            }
            // Le fichier est chargé : ses images passent la porte (jamais celles d'avant).
            MpvEvent::FileLoaded if owner.accepted => {
                if let Some(frames) = &self.frames {
                    frames.open(ticket.0);
                }
                cx.emit(PreviewLoaded { ticket });
            }
            MpvEvent::Property { name, value } if owner.accepted => match (name.as_str(), value) {
                ("eof-reached", Node::Flag(true)) => cx.emit(PreviewEvent::Ended { ticket }),
                ("time-pos", Node::Double(seconds)) => owner.position = Some(seconds),
                _ => {}
            },
            MpvEvent::EndFile {
                reason: EndReason::Error,
                ..
            } if owner.accepted => {
                cx.emit(PreviewEvent::Failed { ticket });
            }
            _ => {}
        }
    }

    /// Le fil de rendu a déposé une image : elle devient l'image peinte.
    pub(super) fn on_frame(&mut self, cx: &mut Context<Self>) {
        let Some(frame) = self.frames.as_ref().and_then(|frames| frames.take()) else {
            return;
        };
        let Some(owner) = self.owner.as_mut() else { return };
        if frame.epoch != owner.ticket.0 {
            return;
        }
        // La première image d'une source : ses bandes noires incrustées se rognent (`letterbox.rs`).
        if !owner.showing {
            let crop = super::letterbox::crop_of(&frame.pixels, frame.width, frame.height);
            tentacle_gpui_kit::cards::preview::trace::line("lecteur", || {
                format!("bandes noires : échelle {crop:.3} ({} × {})", frame.width, frame.height)
            });
            if let (true, Some(core)) = (crop > 1.0, &self.core) {
                core.set("video-zoom", &format!("{:.4}", crop.log2()));
            }
        }
        let Some(pixels) = RgbaImage::from_raw(frame.width, frame.height, frame.pixels) else {
            return;
        };
        let image = Arc::new(RenderImage::new(SmallVec::from_elem(Frame::new(pixels), 1)));
        self.received += 1;
        // L'image d'il y a deux tours quitte l'atlas ; celle d'avant y reste une image de plus (la
        // scène déjà dessinée la référence encore).
        if let Some(stale) = std::mem::replace(&mut self.previous, self.current.replace(image)) {
            cx.drop_image(stale, None);
        }
        let ticket = owner.ticket;
        if !owner.showing {
            owner.showing = true;
            cx.emit(PreviewEvent::FirstFrame { ticket });
        }
        cx.notify();
    }
}
