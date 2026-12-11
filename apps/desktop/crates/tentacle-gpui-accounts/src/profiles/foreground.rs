//! Le RETOUR AU PREMIER PLAN : la fenêtre de l'app redevient active (on y revient d'une autre app,
//! d'une autre fenêtre) — l'offre de « Qui regarde ? » se relit (`offer::foreground`), et avec elle
//! la PHOTO du sujet en cours : changée depuis un autre appareil pendant que la session restait
//! ouverte, elle ne paraissait qu'au redémarrage. Au plus une relecture par minute : le rythme de
//! l'annuaire du moteur en direct (`accounts/direct/people.rs`, relu au plus une fois par minute),
//! qu'une relecture plus serrée ne rafraîchirait pas.
//!
//! GPUI ne dit l'activation d'une fenêtre qu'à une entité qui l'observe AVEC cette fenêtre : un
//! calque de racine, que la coquille rend dans la fenêtre principale et qui ne montre rien, s'y
//! abonne à son premier rendu (et de nouveau si la fenêtre change).
use std::time::{Duration, Instant};

use gpui::{AnyWindowHandle, App, AppContext, Subscription};
use tentacle_gpui_kit::layers;

/// L'écart minimal entre deux relectures de l'offre au retour au premier plan.
pub const REREAD_EVERY: Duration = Duration::from_secs(60);

/// Relire maintenant ? Jamais lue, ou lue il y a au moins `REREAD_EVERY`.
pub fn due(last: Option<Instant>, now: Instant) -> bool {
    last.is_none_or(|at| now.saturating_duration_since(at) >= REREAD_EVERY)
}

/// L'abonnement à l'activation de la fenêtre principale.
#[derive(Default)]
struct Watch {
    window: Option<AnyWindowHandle>,
    _activation: Option<Subscription>,
}

pub fn install(cx: &mut App) {
    let watch = cx.new(|_| Watch::default());
    layers::register(cx, layers::OVERLAY, move |window, cx| {
        let handle = window.window_handle();
        if watch.read(cx).window != Some(handle) {
            watch.update(cx, |watch, cx| {
                watch.window = Some(handle);
                watch._activation = Some(cx.observe_window_activation(window, |_, window, cx| {
                    if window.is_window_active() {
                        super::offer::foreground(cx);
                    }
                }));
            });
        }
        None
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_offer_is_read_again_at_most_once_a_minute() {
        let now = Instant::now();
        assert!(due(None, now), "jamais lue");
        assert!(!due(Some(now), now), "à l'instant");
        assert!(!due(Some(now), now + REREAD_EVERY - Duration::from_millis(1)));
        assert!(due(Some(now), now + REREAD_EVERY), "une minute après");
        // Une lecture datée après `now` (horloge des tâches) ne fait jamais relire.
        assert!(!due(Some(now + Duration::from_secs(1)), now));
    }
}
