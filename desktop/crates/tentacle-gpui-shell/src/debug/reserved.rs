//! Les places de la référence (`debugActionsPlayer.ts`, `debugActionsDisplay.ts`,
//! `debugActionsApp.ts`) que la coquille ne peut pas tenir elle-même : RÉSERVÉES avec leur raison
//! (`debug::offer`), dans l'ordre et aux touches de CEF. La zone qui les tient les remplace par
//! `debug::add_action` (même identifiant), quel que soit l'ordre des lancements.
use tentacle_gpui_kit::debug::{self, DebugAction, DebugGroup, DebugStatus};

/// (identifiant, groupe, libellé, touche, phrase, raison de l'absence)
const PLACES: &[(&str, DebugGroup, &str, &str, &str, &str)] = &[
    (
        "whats-new",
        DebugGroup::App,
        "Écran des nouveautés",
        "n",
        "L'écran « Quoi de neuf » de la version, pour le regarder.",
        "à poser par comptes (l'écran des nouveautés)",
    ),
    (
        "network-clear",
        DebugGroup::App,
        "Vider le journal réseau",
        "r",
        "Le journal des requêtes du diagnostic.",
        "pas de journal réseau dans le bureau GPUI",
    ),
    (
        "hdr-allow",
        DebugGroup::Display,
        "Transmission HDR autorisée",
        "h",
        "Laisser l'écran passer en HDR pour une lecture HDR.",
        "à poser par lecteur",
    ),
    (
        "passthrough",
        DebugGroup::Display,
        "Passthrough HDR (mpv)",
        "p",
        "La sortie de mpv sans conversion.",
        "à poser par lecteur",
    ),
    (
        "tone-mapping",
        DebugGroup::Display,
        "Tone-mapping",
        "t",
        "La courbe de mpv pour ramener le HDR à l'écran.",
        "à poser par lecteur",
    ),
    (
        "gamut",
        DebugGroup::Display,
        "Gamut cible",
        "g",
        "L'espace de couleurs visé par mpv.",
        "à poser par lecteur",
    ),
    (
        "shown",
        DebugGroup::Display,
        "Image affichée",
        "i",
        "Ce que mpv dit de l'image à l'écran (source, cible, HDR).",
        "à poser par lecteur",
    ),
    (
        "surface",
        DebugGroup::Display,
        "Capturer la surface",
        "c",
        "Une capture de la surface vidéo.",
        "à poser par lecteur",
    ),
    (
        "mpv-off",
        DebugGroup::Player,
        "Lecteur mpv coupé",
        "m",
        "La page fait comme si mpv n'existait pas.",
        "pas de lecteur de secours dans le bureau GPUI : mpv seul",
    ),
    (
        "mpv-fail",
        DebugGroup::Player,
        "Simuler mpv en panne",
        "x",
        "Fait tomber le lecteur comme une vraie panne.",
        "à poser par lecteur (pannes simulées)",
    ),
    (
        "hwdec",
        DebugGroup::Player,
        "Décodage matériel",
        "d",
        "mpv : hwdec.",
        "à poser par lecteur",
    ),
];

/// Les places réservées d'un groupe, dans l'ordre de la référence.
pub fn install(cx: &mut gpui::App, only: DebugGroup) {
    for &(id, group, label, key, hint, why) in PLACES.iter().filter(|place| place.1 == only) {
        let action = DebugAction::button(id, group, label, key)
            .hint(hint)
            .status(move |_| DebugStatus::unavailable(why));
        debug::offer(cx, action);
    }
}
