//! Le LECTEUR dans le menu de débogage (`debugActionsPlayer.ts`, `debugActionsDisplay.ts`,
//! `playerDebugData.ts` de la référence) : ses actions, ses sections du diagnostic (le verdict
//! « Lecture » d'abord), le badge posé sur la vidéo et la page d'essai (`/dev/lecture`).
//!
//! Chaque action dit ses BESOINS : hors lecture, ce qui agit sur une lecture n'est pas montré
//! (jamais une ligne grisée) ; ce qui tient à un autre système non plus (la bascule HDR de l'écran :
//! Windows). Les bascules de mpv agissent EN DIRECT, sur cette lecture seulement.
//! Développement seulement (`TENTACLE_DEBUG_MENU=1`).
mod failures;
mod sections;
mod test_page;
mod verdict;

use gpui::{App, Entity, PathPromptOptions};
use tentacle_gpui_kit::debug::{
    self, DebugAction, DebugBadge, DebugContext, DebugGroup, DebugStatus, Need, Os, ScreenHdr,
};

use crate::hardware_decoding::{self, HardwareDecoding};
use crate::stage::current_player;
use crate::video::Player;

const NO_PLAYBACK: &str = "aucune lecture en cours";

/// Le lecteur que le débogage LIT : celui de la scène, sinon celui de la page d'essai.
fn subject(cx: &App) -> Option<Entity<Player>> {
    current_player(cx).or_else(|| test_page::player(cx))
}

/// L'écran de la fenêtre est-il en HDR ? Chaque système a son témoin : Windows, l'interrupteur de
/// l'écran ; macOS, la plage étendue que l'écran PEUT donner (EDR potentiel > 1) ; Linux, ce que la
/// coquille a lu du bureau (`debug::screen_hdr` : KDE) ; sous X11, jamais (X.Org n'a pas de HDR).
/// Ce qui ne se lit pas : INCONNU.
fn screen_hdr(ctx: &DebugContext, player: &Player, cx: &App) -> ScreenHdr {
    let of = |on: bool| if on { ScreenHdr::On } else { ScreenHdr::Off };
    match ctx.platform.os {
        Os::Linux if !ctx.platform.wayland => ScreenHdr::Off,
        Os::Windows => crate::hdr::display_hdr_active().map_or(ScreenHdr::Unknown, of),
        Os::MacOs => player.diagnostics()["edr"]
            .as_array()
            .and_then(|edr| edr.get(1)?.as_f64())
            .map_or(ScreenHdr::Unknown, |potential| of(potential > 1.0)),
        Os::Linux => debug::screen_hdr(cx),
    }
}

fn property(cx: &App, name: &str) -> Option<String> {
    subject(cx)?.read(cx).mpv_property(name)
}

fn live(name: &'static str) -> impl Fn(&App) -> DebugStatus + 'static {
    move |cx| DebugStatus::value(property(cx, name).unwrap_or_else(|| "?".to_owned()))
}

/// Fait tourner une propriété parmi `values` (la suivante de la valeur en cours).
fn cycle(
    name: &'static str,
    values: &'static [&'static str],
) -> impl Fn(Option<&str>, &mut gpui::Window, &mut App) -> String {
    move |_, _, cx| {
        let Some(player) = subject(cx) else {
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
fn shown(cx: &App) -> String {
    let Some(player) = subject(cx) else {
        return NO_PLAYBACK.to_owned();
    };
    let line = player.read(cx).diagnostics();
    let text = |key: &str| line.get(key).and_then(|value| value.as_str()).unwrap_or("?").to_owned();
    let decoder = match property(cx, "hwdec-current").as_deref() {
        None => "?".to_owned(),
        Some("no") => "logiciel".to_owned(),
        Some(decoder) => decoder.to_owned(),
    };
    format!(
        "{} → {} · {} · décodage {decoder}",
        text("source"),
        text("target"),
        text("hdr")
    )
}

fn setting_label(choice: HardwareDecoding) -> &'static str {
    match choice {
        HardwareDecoding::Auto => "réglage : auto",
        HardwareDecoding::Copy => "réglage : copie mémoire",
        HardwareDecoding::Off => "réglage : logiciel",
    }
}

/// « Décodage matériel » : pendant une lecture, `hwdec` de mpv en direct ; hors lecture, le RÉGLAGE
/// de l'appareil (Réglages › Lecture), pris à la prochaine lecture.
fn hwdec_action() -> DebugAction {
    DebugAction::switch("hwdec", DebugGroup::Player, "Décodage matériel", "d")
        .hint("En lecture : hwdec de mpv, en direct (cette lecture seulement). Hors lecture : le réglage de l'appareil, pris à la prochaine lecture.")
        .needs(&[Need::Video])
        .status(|cx| match subject(cx) {
            Some(player) => {
                let current = player.read(cx).mpv_property("hwdec-current").unwrap_or_default();
                let on = !current.is_empty() && current != "no";
                DebugStatus {
                    on: Some(on),
                    value: Some(if on { current } else { "logiciel".to_owned() }),
                    unavailable: None,
                }
            }
            None => {
                let choice = hardware_decoding::hwdec_choice(cx);
                DebugStatus {
                    on: Some(choice != HardwareDecoding::Off),
                    value: Some(setting_label(choice).to_owned()),
                    unavailable: None,
                }
            }
        })
        .run(|_, _, cx| match subject(cx) {
            Some(player) => {
                let player = player.read(cx);
                let off = player.mpv_property("hwdec").as_deref() == Some("no");
                // Rallumé : la liste de l'appareil (jamais une valeur seule), sinon le repli sûr.
                let list = Some(hardware_decoding::mpv_hwdec_value())
                    .filter(|list| *list != "no")
                    .unwrap_or("auto-safe");
                let next = if off { list } else { "no" };
                player.mpv_set("hwdec", next);
                format!("hwdec = {next} (en direct, cette lecture seulement)")
            }
            None => {
                let next = match hardware_decoding::hwdec_choice(cx) {
                    HardwareDecoding::Off => HardwareDecoding::Auto,
                    _ => HardwareDecoding::Off,
                };
                hardware_decoding::set_hwdec_choice(next, cx);
                format!("décodage matériel — {} (pris à la prochaine lecture)", setting_label(next))
            }
        })
}

/// « Lire un fichier local » : le sélecteur du système, puis la page d'essai.
fn open_local_file(cx: &mut App) -> String {
    if let Some(path) = test_page::bench_file() {
        test_page::open(path, cx);
        return "fichier du banc (TENTACLE_DEBUG_FILE) ouvert dans la page d'essai".to_owned();
    }
    let chosen = cx.prompt_for_paths(PathPromptOptions {
        files: true,
        directories: false,
        multiple: false,
        prompt: Some("Lire".into()),
    });
    cx.spawn(async move |cx| {
        if let Ok(Ok(Some(paths))) = chosen.await
            && let Some(path) = paths.into_iter().next()
        {
            cx.update(|cx| test_page::open(path, cx));
        }
    })
    .detach();
    "choisis un fichier vidéo : il se joue dans la page d'essai, son coupé".to_owned()
}

/// Les actions du lecteur, dans l'ordre de la référence. PUR à la construction (testé par plateforme).
pub(crate) fn build() -> Vec<DebugAction> {
    let mut actions = vec![
        DebugAction::switch("hdr-allow", DebugGroup::Display, "Bascule HDR de l'écran autorisée", "h")
            .hint("Le réglage de Réglages › Lecture : l'écran passe en HDR le temps d'un film HDR, puis revient.")
            .needs(&[Need::HdrSwitch])
            .status(|cx| DebugStatus::on(crate::hdr::hdr_auto(cx)))
            .run(|_, _, cx| {
                let next = !crate::hdr::hdr_auto(cx);
                crate::hdr::set_hdr_auto(next, cx);
                format!("bascule HDR de l'écran {}", if next { "autorisée" } else { "refusée" })
            }),
        DebugAction::switch("passthrough", DebugGroup::Display, "Passthrough HDR (mpv)", "p")
            .hint("target-colorspace-hint : transmettre le signal tel quel, ou laisser mpv convertir.")
            .needs(&[Need::Playback, Need::HdrOutput])
            .status(|cx| DebugStatus::on(property(cx, "target-colorspace-hint").as_deref() == Some("yes")))
            .run(cycle("target-colorspace-hint", &["yes", "no"])),
        DebugAction::button("tone-mapping", DebugGroup::Display, "Tone-mapping", "t")
            .hint("La courbe de mpv pour ramener le HDR à l'écran (en direct).")
            .needs(&[Need::Playback])
            .status(live("tone-mapping"))
            .run(cycle(
                "tone-mapping",
                &["auto", "bt.2390", "spline", "st2094-40", "clip"],
            )),
        DebugAction::button("gamut", DebugGroup::Display, "Gamut cible", "g")
            .hint("L'espace de couleurs visé par mpv (target-prim, en direct).")
            .needs(&[Need::Playback])
            .status(live("target-prim"))
            .run(cycle("target-prim", &["auto", "bt.709", "display-p3", "bt.2020"])),
        DebugAction::button("shown", DebugGroup::Display, "Image affichée", "i")
            .hint("Ce que mpv dit de l'image à l'écran : source → sortie, verdict HDR, décodage.")
            .needs(&[Need::Playback])
            .run(|_, _, cx| shown(cx)),
        hwdec_action(),
        DebugAction::button("local-file", DebugGroup::Player, "Lire un fichier local", "o")
            .hint("Une mire ou un film du disque, joué par le vrai lecteur sans serveur (page d'essai, son coupé) : pour éprouver le HDR et le décodage de ce système.")
            .needs(&[Need::Video])
            .run(|_, _, cx| open_local_file(cx)),
    ];
    actions.extend(failures::build());
    actions
}

/// Le badge de la vidéo : pendant une lecture À L'ÉCRAN (la scène hors incrustation, ou la page
/// d'essai), d'après l'état PUBLIÉ du lecteur — aucune lecture synchrone de mpv.
fn badge(cx: &App) -> Option<DebugBadge> {
    let player = test_page::player(cx).or_else(|| crate::stage::PlayerStage::on_screen_player(cx))?;
    let state = player.read(cx).state();
    let video = state.video.as_ref().filter(|_| state.started)?;
    let target = video.target.as_ref().and_then(|target| target.transfer.as_deref());
    let screen = screen_hdr(&debug::context(cx), player.read(cx), cx);
    verdict::badge(video.source.transfer.as_deref(), target, screen)
}

pub fn install(cx: &mut App) {
    if !debug::wanted() {
        return;
    }
    test_page::install(cx);
    debug::update_platform(cx, |traits| {
        traits.hdr_switch = crate::hdr::display_supports_hdr() == Some(true);
    });
    debug::set_playback_probe(cx, |cx| (subject(cx).is_some(), current_player(cx).is_some()));
    debug::set_badge(cx, badge);
    debug::add_sections(cx, sections::all);
    for action in build() {
        debug::add_action(cx, action);
    }
}

#[cfg(test)]
mod tests;
