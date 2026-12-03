//! Les PANNES SIMULÉES du menu de débogage (`mpv_fault` de CEF, l'annonce `server:jellyfin`) : elles
//! passent par les écrans de la SCÈNE (diagnostic par cause, bandeau de panne) — elles n'existent
//! donc que pendant une lecture sur la scène, jamais sur la page d'essai.
use gpui::App;
use tentacle_gpui_kit::debug::{DebugAction, DebugGroup, Need};

use crate::stage::current_player;

pub(super) fn build() -> Vec<DebugAction> {
    vec![
        DebugAction::button("mpv-fail", DebugGroup::Failures, "Simuler mpv en panne", "x")
            .hint(
                "Fait tomber le lecteur comme une vraie panne : l'échec est diagnostiqué et dit par cause. « Fichier gardé disparu » : l'écran du titre hors ligne introuvable.",
            )
            .choices(&[
                ("fatal", "Chute en lecture"),
                ("init", "Init refusée"),
                ("load", "Ouverture en échec"),
                ("missing", "Fichier gardé disparu"),
            ])
            .needs(&[Need::StagePlayback])
            .run(|choice, _, cx| fail_mpv(choice, cx)),
        DebugAction::button(
            "jellyfin-outage",
            DebugGroup::Failures,
            "Simuler une panne de Jellyfin",
            "j",
        )
        .hint("Comme une annonce du serveur (`server:jellyfin`) : redémarrage, arrêt, puis retour.")
        .choices(&[("restarting", "Redémarre"), ("down", "Arrêté"), ("up", "Revenu")])
        .needs(&[Need::StagePlayback])
        .run(|choice, _, cx| {
            use tentacle_core::library::health::outage::JellyfinHealthState;
            let state = match choice {
                Some("down") => JellyfinHealthState::Down,
                Some("up") => JellyfinHealthState::Up,
                _ => JellyfinHealthState::Restarting,
            };
            let stage = crate::stage::stage(cx);
            stage.update(cx, |stage, cx| stage.simulate_outage(state, cx));
            format!("Jellyfin simulé : {state:?}")
        }),
    ]
}

/// La panne simulée de mpv, sur la lecture en cours : `fatal` (une fin de fichier en erreur
/// générique, −20 : mpv s'arrête — ici mis en pause, image et son), `init` (le cœur refusé),
/// `load` (« loading failed », −13), `missing` (le fichier gardé n'est plus sur le disque).
fn fail_mpv(choice: Option<&str>, cx: &mut App) -> String {
    use crate::contract::PlayerErrorCode;
    let Some(player) = current_player(cx) else {
        return super::NO_PLAYBACK.to_owned();
    };
    let (code, engine_code, label) = match choice {
        Some("init") => (PlayerErrorCode::EngineFailed, None, "init refusée"),
        Some("load") => (PlayerErrorCode::Network, Some(-13), "ouverture en échec (−13)"),
        Some("missing") => (PlayerErrorCode::MediaMissing, Some(-13), "fichier gardé disparu"),
        _ => (PlayerErrorCode::Unknown, Some(-20), "chute en lecture (−20)"),
    };
    player.update(cx, |player, cx| {
        player.mpv_set("pause", "yes");
        player.inner.fail(code, engine_code);
        player.publish(cx);
    });
    format!("mpv simulé en panne : {label}")
}
