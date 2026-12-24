//! Le VERRE NATIF du bureau (macOS 26) : la coquille est l'HÔTE du vrai `NSGlassEffectView` d'AppKit
//! (classe PUBLIQUE) que les surfaces du kit déclarent (`tentacle_gpui_kit::glass`).
//!
//! Le montage (`refonte/vague4b/verre/rapport.md`) : le rendu de GPUI, retouché
//! (`apps/desktop/vendor/gpui-pre-apple`), découpe chaque image — la page dans la couche de GPUI, les
//! verres posés au-dessus par l'hôte (`host`), leur contenu dans des couches Metal « dessus ». Une
//! seule fenêtre : clavier, survols, infobulles, animations restent ceux de GPUI.
//!
//! La porte : le réglage « Liquid Glass » (Réglages › Apparence), ALLUMÉ d'office comme la 1.50.0 ;
//! `TENTACLE_LIQUID_GLASS=off` le coupe au lancement (le banc « sans verre »). Ailleurs que macOS 26 :
//! rien de déclaré, le rendu d'avant au pixel près.
#[cfg(target_os = "macos")]
mod host;
mod lab;
#[cfg(target_os = "macos")]
mod leaving;
#[cfg(target_os = "macos")]
pub(crate) mod native;
#[cfg(target_os = "macos")]
mod shape;
#[cfg(target_os = "macos")]
mod stack;
#[cfg(all(test, target_os = "macos"))]
mod tests;
#[cfg(target_os = "macos")]
mod tone;

use gpui::{App, AppContext, Context, Entity, Global, Subscription, Window};
use tentacle_gpui_kit::glass::setting;
use tentacle_gpui_kit::route;

/// Suit l'adresse : la surface affichée (Octave sous `/octave`) choisit le réglage qui ouvre la porte.
struct RouteWatch {
    _route: Subscription,
}

struct KeepRouteWatch(#[allow(dead_code)] Entity<RouteWatch>);

impl Global for KeepRouteWatch {}

/// Le labo du verre (`/dev/verre/:fond`) est posé (une fois).
struct LabRegistered;

impl Global for LabRegistered {}

fn follow_surface(cx: &mut App) {
    let octave = route::current(cx).path.starts_with("/octave");
    setting::set_octave_shown(octave, cx);
}

/// Pourquoi le verre est (ou n'est pas) posé — dit une fois au lancement.
fn verdict() -> &'static str {
    if std::env::var("TENTACLE_LIQUID_GLASS").is_ok_and(|v| v == "off") {
        return "forced-off";
    }
    #[cfg(target_os = "macos")]
    {
        if native::supported() { "native" } else { "missing-class" }
    }
    #[cfg(not(target_os = "macos"))]
    {
        "not-macos"
    }
}

/// AVANT d'ouvrir la fenêtre : là où le verre natif peut vivre, la source d'images classique de GPUI
/// plutôt que le `CAMetalDisplayLink`, dont la page arrive une ou deux trames APRÈS les couches
/// « dessus » des verres (H-19 : le « glitch de V-Sync » en passant d'un menu de l'en-tête à l'autre,
/// mesuré au banc `TENTACLE_GLASS_TRACE` ; `vendor/gpui-pre-apple/src/display_link.rs`).
pub(crate) fn prepare_frame_source() {
    #[cfg(target_os = "macos")]
    if verdict() == "native" {
        gpui_apple::display_link::refuse_metal_link();
    }
}

/// Pose le verre sur la fenêtre principale (à sa naissance) : l'hôte, puis la porte du kit selon
/// le réglage de l'appareil.
pub(crate) fn install(window: &Window, cx: &mut App) {
    let verdict = verdict();
    let capable = verdict == "native";
    if !cx.has_global::<LabRegistered>() {
        cx.set_global(LabRegistered);
        lab::register(cx);
    }
    let on = setting::start(capable, cx);
    log::info!(
        "[liquid-glass] {verdict}, réglage {}",
        if on { "allumé" } else { "coupé" }
    );
    if capable && !cx.has_global::<KeepRouteWatch>() {
        let watch = cx.new(|cx: &mut Context<RouteWatch>| RouteWatch {
            _route: route::observe(cx, |_, cx| follow_surface(cx)),
        });
        cx.set_global(KeepRouteWatch(watch));
        follow_surface(cx);
    }
    #[cfg(target_os = "macos")]
    if capable && let Some(view) = native::view_of(window) {
        host::register(view);
    }
    #[cfg(not(target_os = "macos"))]
    let _ = window;
}
