//! LE SON de la bande-annonce d'une carte de bibliothèque : le rond, la réglette, ce que l'appareil retient.
//! Un banc reste muet quoi qu'il arrive (`TENTACLE_MUTE`).
use gpui::Context;

use super::{port, sound};
use crate::cards::TitleCard;
use crate::theme;

impl TitleCard {
    /// Le groupe du son est survolé : la réglette se déplie (150 / 180 ms), ou se replie.
    pub(super) fn sound_hovered(&mut self, hovered: bool, cx: &mut Context<Self>) {
        if self.sound_hover != hovered {
            self.sound_hover = hovered;
            let target = if hovered { 1.0 } else { 0.0 };
            self.sound_open
                .go(target, std::time::Duration::from_millis(180), theme::ease_out());
            cx.notify();
        }
    }

    /// La réglette : le volume, retenu sur l'appareil ; zéro coupe le son, plus de zéro le rend.
    pub(super) fn set_preview_volume(&mut self, volume: f64, cx: &mut Context<Self>) {
        if std::env::var_os("TENTACLE_MUTE").is_some() {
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

    /// Le bouton du son de la mini-carte.
    pub(super) fn toggle_preview_sound(&mut self, cx: &mut Context<Self>) {
        let Some(drive) = self.preview.as_mut() else {
            return;
        };
        // Un banc reste muet quoi qu'il arrive.
        if std::env::var_os("TENTACLE_MUTE").is_some() {
            return;
        }
        drive.muted = !drive.muted;
        // Retenu sur l'appareil pour les aperçus suivants (la référence).
        sound::set_muted(drive.muted, cx);
        if let (Some(ticket), Some(port)) = (drive.ticket, port::port(cx)) {
            port.set_muted(ticket, drive.muted, cx);
        }
        cx.notify();
    }
}
