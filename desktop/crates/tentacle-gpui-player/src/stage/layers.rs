//! Les calques ÉPHÉMÈRES de la scène : le témoin de lecture / pause au centre, la pilule de saut,
//! puis la coquille de lecture (passage à sauter, suite). Chacun redemande une image tant qu'il
//! vit ou qu'un décompte court — jamais au repos.

use std::time::Instant;

use gpui::{AnyElement, App, Context, IntoElement, ParentElement, Styled, Window};
use tentacle_gpui_kit::motion;

use super::PlayerStage;
use crate::chrome::flash::{FLASH, SKIP_BADGE, playback_badge, skip_badge};
use crate::chrome::settle::settle;
use crate::chrome::spinner::spinner;
use crate::chrome::tokens::SETTLE;

impl PlayerStage {
    fn buffering(&self, cx: &Context<Self>) -> bool {
        self.playing
            .as_ref()
            .is_some_and(|playing| playing.player.read(cx).state().buffering)
    }

    /// Le niveau du rail survolé (0 → 1, sur le ressort « posé », 275 ms) ; la cible suit le
    /// pointeur. La transition du kit demande ses images tant qu'elle bouge.
    pub(super) fn lift_level(&self, lifted: bool, window: &mut Window, cx: &mut App) -> f32 {
        motion::transition("player-lift", lifted, SETTLE, settle(), window, cx)
    }

    /// Le témoin central et la pilule de saut : au-dessus de l'image, sous l'habillage.
    pub(super) fn witness_layers(
        &mut self,
        started: bool,
        now: Instant,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let mut layers = Vec::new();
        // Un menu qui s'efface (120 ms) : une image de plus (survols et rail : le kit).
        if self.chrome.panel_leaving.get().is_some() {
            window.request_animation_frame();
        }
        // L'anneau d'attente : la lecture a commencé et le lecteur attend des données.
        if started && self.buffering(cx) {
            layers.push(spinner().into_any_element());
        }
        if let Some((kind, born)) = self.chrome.flash {
            let age = now.saturating_duration_since(born);
            if age < FLASH && started {
                layers.push(playback_badge(kind, age.as_secs_f32() / FLASH.as_secs_f32()).into_any_element());
                window.request_animation_frame();
            } else {
                self.chrome.flash = None;
            }
        }
        if let Some((delta, at)) = self.chrome.skip {
            let age = now.saturating_duration_since(at);
            if age < SKIP_BADGE {
                // `fadeIn 0.12s`.
                let opacity = (age.as_secs_f32() / 0.12).min(1.0);
                layers.push(skip_badge(delta, opacity).into_any_element());
                window.request_animation_frame();
            } else {
                self.chrome.skip = None;
            }
        }
        layers
    }

    /// La coquille de lecture : au-dessus des commandes quand elles sont là, au pied sinon.
    pub(super) fn overlay_layers(
        &mut self,
        started: bool,
        now: Instant,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if !started {
            return None;
        }
        let lift = self.chrome.presence.level(now, 0);
        let still = self.still_layer(lift, window, cx);
        // L'encart prend le coin : la pilule et la carte « À suivre » s'effacent, pas l'affiche
        // pleine de fin (`overlayBesideStillWatching`).
        let overlay = if still.is_some() && !self.final_card_shown(cx) {
            None
        } else {
            self.overlay_layer(lift, now, window.viewport_size(), cx)
        };
        if overlay.as_ref().is_some_and(|(_, counting)| *counting) {
            window.request_animation_frame();
        }
        let overlay = overlay.map(|(layer, _)| layer);
        match (overlay, still) {
            (None, None) => None,
            (Some(layer), None) | (None, Some(layer)) => Some(layer),
            (Some(layer), Some(still)) => Some(
                gpui::div()
                    .absolute()
                    .inset_0()
                    .child(layer)
                    .child(still)
                    .into_any_element(),
            ),
        }
    }
}
