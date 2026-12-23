//! Watch Together, tickets, notifications, statistiques, « voir en tant que ».
//!
//! Session `ensemble` (vague 4). Une vue seulement : toute donnée et toute règle passent par
//! `tentacle-client` (`ask(Intent) → Answer`).

mod art;
mod notifications;
mod stats;
mod wt;

use gpui::App;

/// Branche la crate dans l'app (routes, raccourcis, globaux) : appelée une fois par le binaire.
pub fn init(cx: &mut App) {
    notifications::init(cx);
    wt::init(cx);
    stats::init(cx);
    // Échap ferme le panneau ouvert de la barre (`FloatingLayer` : Échap = `onDismiss`). On OBSERVE
    // la touche sans la prendre : la modale, la palette, le lecteur gardent leur Échap.
    cx.observe_keystrokes(|event, _, cx| {
        if event.keystroke.key == "escape" {
            notifications::close(cx);
            wt::close(cx);
            if wt::affinity_escape(cx) {
                tentacle_gpui_kit::comeback::escape_spent();
            }
        }
    })
    .detach();
}
