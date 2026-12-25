//! Le LECTEUR du bureau GPUI (session `lecteur`, vague 4).
//!
//! - `contract/` : ce qu'on demande au lecteur et ce qu'il dit (types sans cadre) ;
//! - `video/` : libmpv (chargée à l'exécution), la surface native SOUS la vue de GPUI, le lecteur
//!   (`Player`, une entité de GPUI) et sa place dans l'arbre (`video_slot`) ;
//! - `session/` : la séance de lecture par le moteur (flux, pistes, qualité, suivi) ;
//! - `pip/` : l'image dans l'image (la couche prêtée à une fenêtre native) ;
//! - `stage/` : la scène du lecteur, hors des routes (« Lire » l'ouvre) ;
//! - `chrome/` : l'habillage du lecteur (chargement, commandes à l'encre, menus, témoins) ;
//! - `preview/` : l'aperçu des bandes-annonces au cadre d'une carte (UN lecteur partagé) ;
//! - `hooks` : ce que l'app prête (garde des variables de banc, purge de l'allocateur) ;
//! - `keep_awake` : l'ordinateur ne s'endort pas pendant une lecture (vidéo : l'écran ; musique : le système).
//!
//! Le contrat pour les autres zones : `NOTES/lecteur/CONTRAT.md`.

#[cfg(target_os = "macos")]
mod background_mac;
pub mod chrome;
pub mod contract;
mod debug_actions;
pub mod hardware_decoding;
pub mod hdr;
pub mod hooks;
pub mod keep_awake;
pub mod media_session;
mod opening_sound;
pub mod pip;
pub mod preview;
mod remote_control;
pub mod session;
pub mod stage;
pub mod trailer;
pub mod video;

pub use stage::{PlayerStage, WatchTarget, set_client, stage};

/// Branche la crate dans l'app, AVANT la première fenêtre : la scène du lecteur et sa route
/// (`/watch/:itemId`), le lecteur d'aperçu — sans aucun cœur de mpv (ils viennent à la première
/// demande). Un banc (canal du socle ouvert) est toujours MUET, et son PiP ne passe jamais devant
/// (`hooks::silent`, `hooks::background`).
/// Les réglages de l'appareil que le lecteur lit sans contexte (le décodeur, le HDR automatique) :
/// à l'installation, puis à chaque lecture (Réglages les écrit par les clés de l'appareil).
pub(crate) fn read_device_settings(cx: &gpui::App) {
    hardware_decoding::install(cx);
    hdr::install(cx);
}

pub fn init(cx: &mut gpui::App) {
    // Banc en arrière-plan (macOS) : une fois la fenêtre ouverte, l'app ne garde jamais le premier plan.
    #[cfg(target_os = "macos")]
    cx.defer(|_| background_mac::settle());
    video::prepare_platform();
    video::warm::install(cx);
    read_device_settings(cx);
    stage::install(cx);
    // La sortie de l'app (et la mise à jour, `shell/update_ui/settle.rs`) : la lecture se ferme — PiP
    // compris —, l'aperçu d'une carte s'arrête, les derniers rapports sont attendus (`shell/exit.rs`).
    tentacle_gpui_kit::playback::on_app_leaving(tentacle_gpui_kit::playback::Farewell {
        close: |cx| {
            stage(cx).update(cx, |stage, cx| stage.close(cx));
            preview::player(cx).update(cx, |preview, cx| preview.release_any(cx));
        },
        pending: session::has_pending_reports,
    });
    tentacle_gpui_kit::playback::plug_film_open(|cx| stage(cx).read(cx).is_open());
    // La musique d'Octave tient le système éveillé (M-4) : elle se dit par le kit.
    tentacle_gpui_kit::playback::on_music_playing(keep_awake::report_music);
    preview::player(cx);
    // Les touches média : le moyeu du lecteur derrière le contrat du kit (Octave y passe, M-9).
    media_session::plug();
    // Le tableau de bord d'administration commande le lecteur qui joue, par le même moyeu.
    remote_control::install(cx);
    trailer::init(cx);
    // Le « ta-dum » de l'ouverture : la coquille dit quand, le lecteur sait jouer.
    opening_sound::plug();
    debug_actions::install(cx);
}
