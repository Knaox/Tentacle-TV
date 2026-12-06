//! Les TOUCHES de l'application pendant le PiP (`PipControls.tsx`, `onAppKey`) : la fenêtre PiP ne
//! prend jamais le clavier sous macOS (panneau non activant), c'est la fenêtre principale qui le reçoit.
//! Espace : pause. I : revenir au lecteur — I a réduit, I rend la lecture à la page, par le même
//! chemin que « Revenir au lecteur » (retour de Damien du 06/12 ; la référence web ne le fait pas).
//!
//! Comme la référence : seulement quand rien n'y a le focus — le focus propre au PiP, posé à la
//! réduction (Espace active un bouton focalisé, une lettre s'écrit dans un champ) —, sans touche de
//! modification ; Espace attend la fin du chargement. L'avis de GPUI ne dit pas la répétition d'une
//! touche tenue : une frappe à moins de 250 ms de la précédente est écartée (tenue, elle se répète
//! toutes les quelques dizaines de millisecondes), et I l'est aussi dans la demi-seconde qui suit la
//! réduction (le I qui a réduit, encore tenu, ne la défait pas).

use std::cell::Cell;
use std::time::{Duration, Instant};

use crate::pip::{PipAction, PipSignal};

/// Ce qu'une touche demande pendant le PiP.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum AppKey {
    Pause,
    Restore,
}

/// Pur : la touche et ce qu'elle demande pendant le PiP.
pub(super) fn app_key(key: &str) -> Option<AppKey> {
    match key {
        "space" => Some(AppKey::Pause),
        "i" => Some(AppKey::Restore),
        _ => None,
    }
}

/// Deux frappes plus proches : une touche tenue.
const REPEAT: Duration = Duration::from_millis(250);
/// Après la réduction, I attend : le I qui a réduit peut être encore tenu.
const AFTER_REDUCE: Duration = Duration::from_millis(500);

/// Pur : une frappe compte-t-elle ? `previous` : la frappe d'avant de la même touche ; `reduced` : le
/// moment de la réduction (qui ne retient que I).
pub(super) fn counts(key: AppKey, now: Instant, previous: Option<Instant>, reduced: Option<Instant>) -> bool {
    let fresh = |at: Option<Instant>, gap: Duration| at.is_none_or(|at| now.duration_since(at) >= gap);
    fresh(previous, REPEAT) && (key == AppKey::Pause || fresh(reduced, AFTER_REDUCE))
}

/// L'écoute, pour la vie de l'app.
pub(super) fn install(cx: &mut gpui::App) {
    // La dernière frappe de chaque touche : Espace, puis I.
    let last = Cell::new([None::<Instant>; 2]);
    cx.observe_keystrokes(move |event, window, cx| {
        let stroke = &event.keystroke;
        let Some(key) = app_key(&stroke.key) else { return };
        let now = Instant::now();
        let mut seen = last.get();
        let slot = usize::from(key == AppKey::Restore);
        let previous = seen[slot].replace(now);
        last.set(seen);
        if stroke.modifiers.modified() || event.action.is_some() {
            return;
        }
        let stage = super::super::stage(cx);
        if window.focused(cx).as_ref() != Some(&stage.read(cx).pip_focus) {
            return;
        }
        let Some(session) = stage.read(cx).pip else { return };
        if !counts(key, now, previous, Some(session.since)) {
            return;
        }
        let Some(player) = stage.read(cx).playing.as_ref().map(|playing| playing.player.clone()) else {
            return;
        };
        match key {
            AppKey::Pause => {
                let state = player.read(cx).state();
                if state.started && !state.buffering {
                    stage.update(cx, |stage, cx| stage.toggle_pause(cx));
                }
            }
            // Le geste de « Revenir au lecteur » : l'image regagne la page, puis la route du titre.
            AppKey::Restore => {
                player.update(cx, |player, cx| {
                    player.on_pip_signal(PipSignal::Action(PipAction::Restore), cx)
                });
            }
        }
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn espace_met_en_pause_et_i_revient_au_lecteur() {
        assert_eq!(app_key("space"), Some(AppKey::Pause));
        assert_eq!(app_key("i"), Some(AppKey::Restore));
        assert_eq!(app_key("p"), None);
    }

    #[test]
    fn une_touche_tenue_ne_compte_qu_une_fois() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        // Première frappe, longtemps après la réduction : elle compte.
        assert!(counts(AppKey::Restore, at(2000), None, Some(start)));
        // La répétition d'une touche tenue (40 ms plus tard) : écartée.
        assert!(!counts(AppKey::Restore, at(2040), Some(at(2000)), Some(start)));
        // Une nouvelle frappe, relâchée entre-temps : elle compte.
        assert!(counts(AppKey::Pause, at(2400), Some(at(2000)), Some(start)));
    }

    #[test]
    fn le_i_qui_a_reduit_ne_defait_pas_la_reduction() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        // Juste après la réduction, I attend ; Espace, lui, met déjà en pause.
        assert!(!counts(AppKey::Restore, at(300), None, Some(start)));
        assert!(counts(AppKey::Pause, at(300), None, Some(start)));
        // Passé la demi-seconde, I rend la lecture au lecteur.
        assert!(counts(AppKey::Restore, at(600), None, Some(start)));
    }
}
