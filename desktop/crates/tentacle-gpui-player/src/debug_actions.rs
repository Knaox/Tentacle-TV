//! Les places du LECTEUR dans le menu de débogage (`debugActionsPlayer.ts`,
//! `debugActionsDisplay.ts`), réservées par la coquille (`shell/src/debug/reserved.rs`) : décodage
//! matériel, passthrough HDR, tone-mapping, gamut cible, image affichée. Comme CEF, les bascules
//! agissent EN DIRECT sur la lecture en cours (cette lecture seulement : `hwdec`, `tone-mapping`,
//! `target-prim`, `target-colorspace-hint` sont relues par mpv à la volée). Hors lecture : la raison.
//! Développement seulement (`TENTACLE_DEBUG_MENU=1`).

use gpui::App;
use tentacle_gpui_kit::debug::{self, DebugAction, DebugGroup, DebugStatus};

use crate::stage::current_player;

const NO_PLAYBACK: &str = "aucune lecture en cours";

fn property(cx: &App, name: &str) -> Option<String> {
    current_player(cx)?.read(cx).mpv_property(name)
}

fn live(name: &'static str) -> impl Fn(&App) -> DebugStatus + 'static {
    move |cx| match current_player(cx) {
        None => DebugStatus::unavailable(NO_PLAYBACK),
        Some(player) => DebugStatus::value(player.read(cx).mpv_property(name).unwrap_or_else(|| "?".to_owned())),
    }
}

/// Fait tourner une propriété parmi `values` (la suivante de la valeur en cours).
fn cycle(
    name: &'static str,
    values: &'static [&'static str],
) -> impl Fn(Option<&str>, &mut gpui::Window, &mut App) -> String {
    move |_, _, cx| {
        let Some(player) = current_player(cx) else {
            return NO_PLAYBACK.to_owned();
        };
        let current = player.read(cx).mpv_property(name).unwrap_or_default();
        let at = values.iter().position(|value| *value == current);
        let next = values[at.map_or(0, |at| (at + 1) % values.len())];
        player.read(cx).mpv_set(name, next);
        format!("{name} = {next} (en direct, cette lecture seulement)")
    }
}

/// « Image affichée » : la source et la sortie de mpv, et le verdict HDR (le couple, jamais l'un seul).
fn shown(cx: &App) -> DebugStatus {
    let Some(player) = current_player(cx) else {
        return DebugStatus::unavailable(NO_PLAYBACK);
    };
    let line = player.read(cx).diagnostics();
    let text = |key: &str| line.get(key).and_then(|value| value.as_str()).unwrap_or("?").to_owned();
    let hardware = line.get("hardware").and_then(serde_json::Value::as_bool) == Some(true);
    let decoder = property(cx, "hwdec-current").unwrap_or_else(|| "?".to_owned());
    DebugStatus::value(format!(
        "{} → {} · {} · décodage {}",
        text("source"),
        text("target"),
        text("hdr"),
        if hardware { decoder } else { "logiciel".to_owned() }
    ))
}

pub fn install(cx: &mut App) {
    let actions = [
        DebugAction::switch("hwdec", DebugGroup::Player, "Décodage matériel", "d")
            .hint("mpv : hwdec, en direct (cette lecture seulement).")
            .status(|cx| match current_player(cx) {
                None => DebugStatus::unavailable(NO_PLAYBACK),
                Some(player) => {
                    let current = player.read(cx).mpv_property("hwdec-current").unwrap_or_default();
                    let on = !current.is_empty() && current != "no";
                    DebugStatus {
                        on: Some(on),
                        value: Some(if on { current } else { "logiciel".to_owned() }),
                        unavailable: None,
                    }
                }
            })
            .run(cycle("hwdec", &["no", "auto-safe"])),
        DebugAction::switch("passthrough", DebugGroup::Display, "Passthrough HDR (mpv)", "p")
            .hint("La sortie de mpv sans conversion (target-colorspace-hint).")
            .status(|cx| match property(cx, "target-colorspace-hint") {
                None => DebugStatus::unavailable(NO_PLAYBACK),
                Some(value) => DebugStatus::on(value == "yes"),
            })
            .run(cycle("target-colorspace-hint", &["yes", "no"])),
        DebugAction::button("tone-mapping", DebugGroup::Display, "Tone-mapping", "t")
            .hint("La courbe de mpv pour ramener le HDR à l'écran (en direct).")
            .status(live("tone-mapping"))
            .run(cycle(
                "tone-mapping",
                &["auto", "bt.2390", "spline", "st2094-40", "clip"],
            )),
        DebugAction::button("gamut", DebugGroup::Display, "Gamut cible", "g")
            .hint("L'espace de couleurs visé par mpv (en direct).")
            .status(live("target-prim"))
            .run(cycle("target-prim", &["auto", "bt.709", "display-p3", "bt.2020"])),
        DebugAction::button("shown", DebugGroup::Display, "Image affichée", "i")
            .hint("Ce que mpv dit de l'image à l'écran (source, cible, HDR).")
            .status(shown)
            .run(|_, _, cx| shown(cx).value.or(shown(cx).unavailable).unwrap_or_default()),
    ];
    let actions = actions.into_iter().chain([DebugAction::button(
        "jellyfin-outage",
        DebugGroup::Failures,
        "Simuler une panne de Jellyfin",
        "j",
    )
    .hint("Comme une annonce du serveur (`server:jellyfin`) : redémarrage, arrêt, puis retour.")
    .choices(&[("restarting", "Redémarre"), ("down", "Arrêté"), ("up", "Revenu")])
    .status(|cx| match crate::stage::current_player(cx) {
        None => DebugStatus::unavailable(NO_PLAYBACK),
        Some(_) => DebugStatus::default(),
    })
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
    DebugAction::button("mpv-fail", DebugGroup::Player, "Simuler mpv en panne", "x")
        .hint(
            "Fait tomber le lecteur comme une vraie panne (`mpv_fault` de CEF) : l'échec est diagnostiqué et dit par cause. « Fichier gardé disparu » : l'écran du titre hors ligne introuvable (bureau GPUI).",
        )
        .choices(&[
            ("fatal", "Chute en lecture"),
            ("init", "Init refusée"),
            ("load", "Ouverture en échec"),
            ("missing", "Fichier gardé disparu"),
        ])
        .status(|cx| match crate::stage::current_player(cx) {
            None => DebugStatus::unavailable(NO_PLAYBACK),
            Some(_) => DebugStatus::default(),
        })
        .run(|choice, _, cx| fail_mpv(choice, cx)),
    ]);
    for action in actions {
        debug::add_action(cx, action);
    }
}

/// La panne simulée de mpv, sur la lecture en cours : `fatal` (une fin de fichier en erreur
/// générique, −20 : mpv s'arrête — ici mis en pause, image et son), `init` (le cœur refusé),
/// `load` (« loading failed », −13), `missing` (le fichier gardé n'est plus sur le disque).
fn fail_mpv(choice: Option<&str>, cx: &mut App) -> String {
    use crate::contract::PlayerErrorCode;
    let Some(player) = current_player(cx) else {
        return NO_PLAYBACK.to_owned();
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
