//! Le réglage « Liquid Glass » de l'appareil (Réglages › Apparence) — la clé de la référence
//! (`tentacle_liquid_glass`, `apps/web/src/theme/liquidGlass.ts`) et sa règle de la 1.50.0 :
//!
//! - ALLUMÉ d'office sur un Mac qui sait poser le verre ; ailleurs, coupé (rien ne change) ;
//! - seul l'interrupteur écrit la clé : une valeur gardée est un choix, et reste le sien ;
//! - la bascule de la 1.50.0 vaut UNE fois (`tentacle_liquid_glass_default_on`) : au premier
//!   lancement, un « coupé » d'avant est oublié (il datait d'un défaut coupé) ; coupé ENSUITE, le
//!   verre le reste d'un lancement à l'autre ;
//! - la porte suit la SURFACE AFFICHÉE (`liquidGlassMode.ts`) : sous `/octave`, le réglage d'Octave
//!   (`tentacle_octave_liquid_glass`, ALLUMÉ d'office : absent, il vaut « allumé » quel que soit
//!   Tentacle — `readOctaveLiquidGlass` d'`octaveAppearance.ts`, lot « fl » du 30/10) ; ailleurs,
//!   celui de Tentacle.
use std::sync::atomic::{AtomicBool, Ordering};

use gpui::App;

use crate::device;

/// La clé du réglage (elle traverse : jamais renommée).
pub const KEY: &str = "tentacle_liquid_glass";
/// Posée quand la bascule de la 1.50.0 a eu lieu sur cet appareil.
pub const DEFAULT_ON_MARK: &str = "tentacle_liquid_glass_default_on";
/// Le réglage d'Octave (la clé du moteur, `OCTAVE_LIQUID_GLASS_KEY`).
pub const OCTAVE_KEY: &str = "tentacle_octave_liquid_glass";

static CAPABLE: AtomicBool = AtomicBool::new(false);
static TENTACLE_ON: AtomicBool = AtomicBool::new(false);
/// Le réglage d'Octave : 1 coupé, 2 allumé (absent : allumé).
static OCTAVE_OWN: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(2);
static OCTAVE_SHOWN: AtomicBool = AtomicBool::new(false);

/// La porte du kit d'après la surface affichée.
fn recompute() {
    let tentacle = TENTACLE_ON.load(Ordering::Relaxed);
    let on = if OCTAVE_SHOWN.load(Ordering::Relaxed) {
        OCTAVE_OWN.load(Ordering::Relaxed) == 2
    } else {
        tentacle
    };
    super::set_enabled(capable() && on);
}

/// La clé d'Octave lue : absente ou « true », allumé (2) ; autre chose, coupé (1).
fn octave_own(raw: Option<&str>) -> u8 {
    match raw {
        None | Some("true") => 2,
        Some(_) => 1,
    }
}

/// Ce que dit le stockage : le verre est-il voulu ? Et faut-il faire la bascule de la 1.50.0 ?
/// PUR (testé) : `stored` = la valeur de `KEY`, `marked` = la marque est posée.
pub fn decide(stored: Option<&str>, marked: bool, capable: bool) -> (bool, bool) {
    let migrate = capable && !marked;
    let stored = if migrate { None } else { stored };
    let on = match stored {
        None => capable,
        Some(raw) => raw == "true",
    };
    (capable && on, migrate)
}

/// Au démarrage (la coquille) : ce Mac sait-il poser le verre, et l'utilisateur le veut-il ?
/// Allume ou coupe la porte du kit ; rend l'état posé.
pub fn start(capable: bool, cx: &mut App) -> bool {
    CAPABLE.store(capable, Ordering::Relaxed);
    let stored = device::get(KEY, cx);
    let marked = device::get(DEFAULT_ON_MARK, cx).is_some();
    let (on, migrate) = decide(stored.as_deref(), marked, capable);
    if migrate {
        device::remove(KEY, cx);
        device::set(DEFAULT_ON_MARK, "1", cx);
    }
    TENTACLE_ON.store(on, Ordering::Relaxed);
    OCTAVE_OWN.store(octave_own(device::get(OCTAVE_KEY, cx).as_deref()), Ordering::Relaxed);
    recompute();
    on
}

/// La coquille dit si la surface affichée est Octave (l'adresse est sous `/octave`).
pub fn set_octave_shown(shown: bool, cx: &mut App) {
    if OCTAVE_SHOWN.swap(shown, Ordering::Relaxed) != shown {
        let before = super::enabled();
        recompute();
        if super::enabled() != before {
            cx.refresh_windows();
        }
    }
}

/// L'interrupteur d'Octave (ses Réglages) : garde le choix, allume ou coupe le verre d'Octave.
pub fn set_octave_setting(on: bool, cx: &mut App) {
    if !capable() {
        return;
    }
    device::set(OCTAVE_KEY, if on { "true" } else { "false" }, cx);
    OCTAVE_OWN.store(if on { 2 } else { 1 }, Ordering::Relaxed);
    recompute();
    cx.refresh_windows();
}

/// Le voile des modales FLOUTÉ par le système, verre allumé. Éteint d'office (« Mue ») : ce flou n'a pas de
/// réglage, il est bien plus fort que les 8 points de la maquette et noyait la page dans un gris, surtout
/// en clair ; sans lui, les couleurs du film restent. `TENTACLE_MODAL_BLUR=on` le rend, pour comparer.
pub fn modal_blur() -> bool {
    std::env::var("TENTACLE_MODAL_BLUR").is_ok_and(|v| v == "on")
}

/// Le verre natif est possible ici (macOS 26, pas coupé au lancement) : l'interrupteur existe.
pub fn capable() -> bool {
    CAPABLE.load(Ordering::Relaxed)
}

/// Ce que montre l'interrupteur.
pub fn setting_on(cx: &App) -> bool {
    capable() && device::get(KEY, cx).is_none_or(|raw| raw == "true")
}

/// L'interrupteur : garde le choix, allume ou coupe le verre, redessine les fenêtres.
pub fn set_setting(on: bool, cx: &mut App) {
    if !capable() {
        return;
    }
    device::set(KEY, if on { "true" } else { "false" }, cx);
    TENTACLE_ON.store(on, Ordering::Relaxed);
    recompute();
    cx.refresh_windows();
}

#[cfg(test)]
mod tests {
    use super::{decide, octave_own};

    #[test]
    fn octave_est_allume_d_office_quel_que_soit_tentacle() {
        assert_eq!(octave_own(None), 2);
        assert_eq!(octave_own(Some("true")), 2);
        assert_eq!(octave_own(Some("false")), 1);
    }

    #[test]
    fn allume_d_office_sur_un_mac_capable() {
        assert_eq!(decide(None, false, true), (true, true));
        assert_eq!(decide(None, true, true), (true, false));
    }

    #[test]
    fn un_coupe_d_avant_la_150_est_oublie_une_fois() {
        assert_eq!(decide(Some("false"), false, true), (true, true));
        assert_eq!(decide(Some("false"), true, true), (false, false));
        assert_eq!(decide(Some("true"), true, true), (true, false));
    }

    #[test]
    fn rien_ailleurs_que_macos_26() {
        assert_eq!(decide(None, false, false), (false, false));
        assert_eq!(decide(Some("true"), true, false), (false, false));
    }
}
