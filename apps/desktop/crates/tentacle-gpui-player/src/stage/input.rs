//! Les ENTRÉES du lecteur : le clavier (`useDesktopPlayerShortcuts`) et le pointeur.
//!
//! Espace : lecture / pause · ← / → : −10 s / +30 s · F : plein écran · N / P : épisode suivant /
//! précédent · I : incrustation (et, réduit, retour au lecteur : `pip/keys.rs`) · Échap : ferme un
//! menu, sinon quitte le plein écran, sinon quitte la lecture.

use std::time::Instant;

use gpui::{ClickEvent, Context, DispatchPhase, KeyDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Window};

use super::PlayerStage;
use crate::chrome::tokens::INLINE;
use crate::chrome::volume::volume_at;

/// Ce qu'une touche demande. Pur : la table des raccourcis de la référence.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum KeyIntent {
    TogglePause,
    Skip(f64),
    Fullscreen,
    Episode { next: bool },
    Reduce,
    Escape,
}

pub(crate) fn key_intent(key: &str) -> Option<KeyIntent> {
    Some(match key {
        "space" => KeyIntent::TogglePause,
        "left" => KeyIntent::Skip(-10.0),
        "right" => KeyIntent::Skip(30.0),
        "f" => KeyIntent::Fullscreen,
        "n" => KeyIntent::Episode { next: true },
        "p" => KeyIntent::Episode { next: false },
        "i" => KeyIntent::Reduce,
        "escape" => KeyIntent::Escape,
        _ => return None,
    })
}

/// La fraction de la barre sous le pointeur (la barre va de la marge à la marge).
pub(crate) fn bar_fraction(x: Pixels, width: Pixels) -> f32 {
    let span = width - INLINE * 2.0;
    if span <= Pixels::ZERO {
        return 0.0;
    }
    ((x - INLINE) / span).clamp(0.0, 1.0)
}

impl PlayerStage {
    pub(super) fn on_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.playing.is_none() {
            return;
        }
        // Un échec à l'écran : Échap revient à la fiche, Entrée fait le geste principal.
        if self.on_problem_key(event, window, cx) {
            cx.stop_propagation();
            return;
        }
        // Une touche prouve une présence (« Vous regardez encore ? »).
        self.still_activity(cx);
        let modifiers = event.keystroke.modifiers;
        if modifiers.platform || modifiers.control || modifiers.alt {
            return;
        }
        let Some(intent) = key_intent(event.keystroke.key.as_str()) else {
            return;
        };
        match intent {
            KeyIntent::TogglePause => self.toggle_pause(cx),
            KeyIntent::Skip(delta) => self.skip_by(delta, cx),
            KeyIntent::Fullscreen => self.toggle_fullscreen(window, cx),
            KeyIntent::Episode { next } => self.go_episode(next, cx),
            // Tenue, la touche se répète : une seule réduction (I revient ensuite au lecteur, `pip/keys.rs`).
            KeyIntent::Reduce => {
                if !event.is_held {
                    self.reduce(window, cx);
                }
            }
            KeyIntent::Escape => {
                // Un panneau d'abord, le nôtre puis la discussion du groupe — s'il est À L'ÉCRAN : parti avec
                // les commandes, il ne retient pas la touche.
                let seen = self.chrome.presence.mounted(Instant::now());
                let ours = self.chrome.panel.take().is_some();
                if seen && (ours || super::actions::close_chat(window, cx)) {
                    cx.notify();
                } else if window.is_fullscreen() {
                    self.toggle_fullscreen(window, cx);
                } else {
                    self.leave(cx);
                }
            }
        }
        cx.stop_propagation();
    }

    /// Le pointeur bouge : les commandes paraissent ; un glisser de la barre suit le doigt.
    pub(super) fn on_mouse_move(&mut self, event: &MouseMoveEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.wake(cx);
        self.still_moved(cx);
        if self.chrome.scrub.is_some() {
            let fraction = bar_fraction(event.position.x, window.viewport_size().width);
            self.scrub_to(fraction, cx);
        }
        if self.chrome.volume_drag {
            let volume = volume_at(event.position.x, self.chrome.volume_bounds.get());
            self.set_volume(volume, cx);
        }
    }

    /// Un appui ou un cran de molette : il réveille les commandes où qu'il tombe, et vaut une présence s'il n'a été pris
    /// par personne.
    pub(super) fn on_gesture(&mut self, phase: DispatchPhase, cx: &mut Context<Self>) {
        match phase {
            DispatchPhase::Capture => self.wake(cx),
            DispatchPhase::Bubble => self.still_activity(cx),
        }
    }

    pub(super) fn on_mouse_up(&mut self, _: &MouseUpEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.end_scrub(cx);
        if self.chrome.volume_drag {
            self.chrome.volume_drag = false;
            cx.notify();
        }
    }

    /// Un clic sur l'image : lecture / pause, les menus se ferment ; le double clic bascule en
    /// plus le plein écran (`onClick` + `onDoubleClick` de la référence).
    pub(super) fn on_surface_click(&mut self, event: &ClickEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.toggle_pause(cx);
        if self.chrome.panel.take().is_some() {
            cx.notify();
        }
        if event.click_count() == 2 {
            self.toggle_fullscreen(window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::px;

    use super::*;

    #[test]
    fn the_shortcuts_are_those_of_the_reference() {
        assert_eq!(key_intent("space"), Some(KeyIntent::TogglePause));
        assert_eq!(key_intent("left"), Some(KeyIntent::Skip(-10.0)));
        assert_eq!(key_intent("right"), Some(KeyIntent::Skip(30.0)));
        assert_eq!(key_intent("f"), Some(KeyIntent::Fullscreen));
        assert_eq!(key_intent("n"), Some(KeyIntent::Episode { next: true }));
        assert_eq!(key_intent("p"), Some(KeyIntent::Episode { next: false }));
        assert_eq!(key_intent("i"), Some(KeyIntent::Reduce));
        assert_eq!(key_intent("escape"), Some(KeyIntent::Escape));
        // Le lecteur de bureau n'a ni ↑ / ↓ ni M (ceux du lecteur web).
        assert_eq!(key_intent("up"), None);
        assert_eq!(key_intent("m"), None);
    }

    #[test]
    fn the_bar_spans_the_window_between_its_margins() {
        assert_eq!(bar_fraction(px(34.0), px(1440.0)), 0.0);
        assert_eq!(bar_fraction(px(1406.0), px(1440.0)), 1.0);
        assert!((bar_fraction(px(720.0), px(1440.0)) - 0.5).abs() < 1e-4);
        assert_eq!(bar_fraction(px(0.0), px(1440.0)), 0.0);
    }
}
