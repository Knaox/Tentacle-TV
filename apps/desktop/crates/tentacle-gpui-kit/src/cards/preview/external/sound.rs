//! Le SON de la mini-carte d'une case — les gestes de la carte de bibliothèque (`view.rs`) : le
//! rond du son, la réglette du volume dépliée au survol de leur groupe ; retenus sur l'appareil
//! pour les aperçus suivants (`sound.rs`). Un banc reste muet quoi qu'il arrive.
use std::time::Duration;

use gpui::Context;

use super::super::{port, sound};
use super::session::PreviewSession;
use crate::theme;

fn bench_muted() -> bool {
    std::env::var_os("TENTACLE_MUTE").is_some()
}

impl PreviewSession {
    /// Le groupe du son est survolé : la réglette se déplie, ou se replie.
    pub(super) fn sound_hovered(&mut self, hovered: bool, cx: &mut Context<Self>) {
        if self.sound_hover != hovered {
            self.sound_hover = hovered;
            let target = if hovered { 1.0 } else { 0.0 };
            self.sound_open
                .go(target, Duration::from_millis(180), theme::ease_out());
            cx.notify();
        }
    }

    /// La réglette : le volume, retenu sur l'appareil ; zéro coupe le son, plus de zéro le rend.
    pub(super) fn set_preview_volume(&mut self, volume: f64, cx: &mut Context<Self>) {
        if bench_muted() {
            return;
        }
        sound::set_volume(volume, cx);
        let muted = volume <= 0.0;
        sound::set_muted(muted, cx);
        if let Some(drive) = self.preview.as_mut() {
            drive.muted = muted;
            if let (Some(ticket), Some(port)) = (drive.ticket, port::port(cx)) {
                port.set_volume(ticket, volume, cx);
                port.set_muted(ticket, muted, cx);
            }
        }
        cx.notify();
    }

    /// Le rond du son de la mini-carte.
    pub(super) fn toggle_preview_sound(&mut self, cx: &mut Context<Self>) {
        if bench_muted() {
            return;
        }
        let Some(drive) = self.preview.as_mut() else {
            return;
        };
        drive.muted = !drive.muted;
        sound::set_muted(drive.muted, cx);
        if let (Some(ticket), Some(port)) = (drive.ticket, port::port(cx)) {
            port.set_muted(ticket, drive.muted, cx);
        }
        cx.notify();
    }
}
