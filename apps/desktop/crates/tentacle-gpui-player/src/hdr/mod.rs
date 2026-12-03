//! Le HDR AUTOMATIQUE (`HdrAutoToggle.tsx`, `lib/hdrPreference.ts`, `hdr_session.cpp` de la coquille
//! CEF) : basculer l'écran en HDR le temps d'un film HDR, puis le rendre. Une OPTION de l'appareil,
//! éteinte d'office (une à deux secondes de noir à chaque bascule ; un écran laissé en HDR délave
//! tout le SDR de Windows) ; sans elle, mpv tone-mappe, l'image reste correcte sur un écran SDR.
//!
//! La politique d'une lecture (`HdrSession`) : la préférence gouverne la BASCULE, jamais la
//! TRANSMISSION (`target-colorspace-hint`) — un écran déjà en HDR transmet sans rien demander.
//!   écran SDR + transmission → PQ vers un écran qui ne le lit pas : quasi noir ;
//!   écran HDR sans transmission → mpv tone-mappe, Windows remappe : délavé ;
//!   écran HDR + transmission → le seul bon état.
//! Sans interrupteur à négocier (macOS, Linux), rien n'agit. Clé `tentacle_hdr_auto` (« 1 »/« 0 ») :
//! celle du web, elle ne se renomme jamais. L'API publique sert Réglages › Lecture (zone `comptes`).

#[cfg(windows)]
mod windows;

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use gpui::App;
use tentacle_gpui_kit::device;

const KEY: &str = "tentacle_hdr_auto";

static ALLOWED: AtomicBool = AtomicBool::new(false);
/// La plage du contenu déjà évaluée pour la lecture en cours (une seule évaluation par plage).
static LAST_GAMMA: Mutex<Option<String>> = Mutex::new(None);

/// L'OS a-t-il un interrupteur HDR à négocier ? Windows seulement.
fn negotiated() -> bool {
    cfg!(windows)
}

fn display_active() -> bool {
    #[cfg(windows)]
    let active = windows::probe().1;
    #[cfg(not(windows))]
    let active = false;
    active
}

fn enable_display() -> bool {
    #[cfg(windows)]
    let enabled = windows::enable();
    #[cfg(not(windows))]
    let enabled = false;
    enabled
}

fn restore_display() {
    #[cfg(windows)]
    windows::restore();
}

/// À l'installation du lecteur : la préférence de l'appareil.
pub(crate) fn install(cx: &App) {
    ALLOWED.store(hdr_auto(cx), Ordering::Relaxed);
}

/// `hdrAutoActive` : la bascule est-elle autorisée ?
pub fn hdr_auto(cx: &App) -> bool {
    device::get(KEY, cx).as_deref() == Some("1")
}

/// `setHdrAuto` : éteinte en pleine lecture, elle rend l'écran tout de suite.
pub fn set_hdr_auto(on: bool, cx: &mut App) {
    device::set(KEY, if on { "1" } else { "0" }, cx);
    ALLOWED.store(on, Ordering::Relaxed);
    log(if on {
        "bascule automatique autorisée"
    } else {
        "bascule automatique refusée"
    });
    if !on && let Some(player) = crate::stage::current_player(cx) {
        player.update(cx, |player, _| finish(player));
    }
}

/// `display_hdr_state` : un écran SAIT-il faire du HDR (allumé ou non à cet instant) ? `None` là
/// où la question n'a pas de sens (pas d'interrupteur : macOS, Linux).
pub fn display_supports_hdr() -> Option<bool> {
    #[cfg(windows)]
    let supported = Some(windows::probe().0);
    #[cfg(not(windows))]
    let supported = None;
    supported
}

/// Menu de débogage : l'écran est-il EN HDR à cet instant ? `None` là où il n'y a pas d'interrupteur
/// à lire (macOS, Linux).
pub fn display_hdr_active() -> Option<bool> {
    negotiated().then(display_active)
}

fn log(line: &str) {
    eprintln!("[lecteur] HDR : {line}");
    crate::video::mpv::trace::line("hdr", || serde_json::json!({ "log": line }));
}

/// `HdrSession::evaluate` : la plage du contenu est connue (`video-params/gamma`). Un contenu HDR
/// (PQ, HLG) : l'écran déjà en HDR transmet ; sinon, si l'option l'autorise, l'écran bascule puis
/// transmet ; sinon mpv tone-mappe. La transmission est réaffirmée à chaque passage.
pub(crate) fn evaluate(gamma: &str, player: &crate::video::Player) {
    if !negotiated() {
        return;
    }
    let mut last = LAST_GAMMA.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let fresh = last.as_deref() != Some(gamma);
    if gamma != "pq" && gamma != "hlg" {
        if fresh {
            log(&format!("contenu {gamma}, rien à transmettre"));
            *last = Some(gamma.to_owned());
        }
        return;
    }
    if !fresh {
        return;
    }
    let allowed = ALLOWED.load(Ordering::Relaxed);
    let already = display_active();
    let toggled = !already && allowed && enable_display();
    if already || toggled {
        player.mpv_set("target-colorspace-hint", "yes");
    }
    *last = Some(gamma.to_owned());
    let why = if already {
        "écran déjà en HDR, transmission seule"
    } else if toggled {
        "bascule ok"
    } else if allowed {
        "bascule REFUSÉE, tone-mapping"
    } else {
        "écran SDR et bascule non autorisée, tone-mapping"
    };
    log(&format!("contenu {gamma} — {why}"));
}

/// `HdrSession::finish` : la transmission coupée PUIS l'écran rendu (l'inverse ferait passer du PQ
/// par un écran redevenu SDR : l'image par le noir).
pub(crate) fn finish(player: &crate::video::Player) {
    if !negotiated() {
        return;
    }
    player.mpv_set("target-colorspace-hint", "no");
    restore_display();
    *LAST_GAMMA.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = None;
}
