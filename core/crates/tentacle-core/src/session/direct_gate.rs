//! LA CONNEXION DIRECTE À JELLYFIN, DÉCIDÉE À LA COMPILATION (H-11, décision de Damien du
//! 29/11) : ÉTEINTE dans toute livraison tant qu'il ne l'a pas choisie au moment de livrer
//! (`desktop.yml` › `jellyfin_direct`), allumée en développement par
//! `TENTACLE_JELLYFIN_DIRECT=1 pnpm dev:desktop` — la fonction `jellyfin-direct` de ce crate.
//!
//! Éteinte, le moteur n'offre RIEN du direct : `connect/entry` et `connect/identify` disent
//! `directOffered: false` (une adresse de Jellyfin n'est qu'une adresse qui n'est pas un serveur
//! Tentacle, « Connectez-vous à votre serveur Tentacle »), `connect/discover` ne propose aucun
//! Jellyfin, la connexion directe et le Quick Connect de Jellyfin sont refusés
//! (`jellyfin_direct_off`), « Qui regarde ? » sans serveur ne montre aucun compte, et une
//! session directe gardée ne se rouvre pas. Rien côté client ne la rallume : aucune intention,
//! aucun réglage, aucune variable lue au lancement.
//!
//! Les essais de ce crate (et des crates qui prennent ses doublures, `testing`) la voient
//! ALLUMÉE : ils éprouvent toutes les règles du direct ; l'état éteint s'éprouve par
//! `force_off` (essais seulement).

use crate::door::Refusal;
use crate::host::Platform;

/// Le refus de toute intention du direct quand la connexion directe n'est pas compilée.
pub const REFUSAL_JELLYFIN_DIRECT_OFF: &str = "jellyfin_direct_off";

/// La connexion directe est-elle compilée dans CE moteur ? (Jamais une décision d'exécution.)
pub const BUILT_WITH_JELLYFIN_DIRECT: bool = cfg!(any(feature = "jellyfin-direct", test, feature = "testing"));

#[cfg(test)]
thread_local! {
    static FORCED_OFF: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// La porte : compilée, et pas éteinte par un essai.
pub(crate) fn jellyfin_direct() -> bool {
    #[cfg(test)]
    if FORCED_OFF.with(std::cell::Cell::get) {
        return false;
    }
    BUILT_WITH_JELLYFIN_DIRECT
}

/// `Ok` si le direct existe ici ; sinon le refus `jellyfin_direct_off`.
pub(crate) fn require_jellyfin_direct() -> Result<(), Refusal> {
    if jellyfin_direct() {
        Ok(())
    } else {
        Err(Refusal(REFUSAL_JELLYFIN_DIRECT_OFF))
    }
}

/// La règle : le direct existe sur une plateforme d'APPAREIL (mobile, TV, bureau) quand il est
/// compilé ; le web et le serveur ne l'ont jamais. Plateforme inconnue (hôte muet) : on essaie.
pub(crate) fn direct_offered_for(platform: Option<Platform>, built: bool) -> bool {
    built && !matches!(platform, Some(Platform::Web | Platform::Server))
}

/// Un essai qui éprouve le moteur ÉTEINT : la porte reste fermée tant que la garde vit.
#[cfg(test)]
pub(crate) struct ForcedOff;

#[cfg(test)]
pub(crate) fn force_off() -> ForcedOff {
    FORCED_OFF.with(|cell| cell.set(true));
    ForcedOff
}

#[cfg(test)]
impl Drop for ForcedOff {
    fn drop(&mut self) {
        FORCED_OFF.with(|cell| cell.set(false));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_direct_exists_only_on_a_device_and_only_when_built() {
        for platform in [Platform::Desktop, Platform::Mobile, Platform::Tv] {
            assert!(direct_offered_for(Some(platform), true));
            assert!(!direct_offered_for(Some(platform), false), "éteinte à la compilation");
        }
        for platform in [Platform::Web, Platform::Server] {
            assert!(!direct_offered_for(Some(platform), true), "jamais le web ni le serveur");
        }
        assert!(direct_offered_for(None, true));
        assert!(!direct_offered_for(None, false));
    }

    #[test]
    fn a_test_can_close_the_gate_and_it_reopens_after() {
        assert!(jellyfin_direct());
        {
            let _off = force_off();
            assert!(!jellyfin_direct());
            assert_eq!(require_jellyfin_direct(), Err(Refusal(REFUSAL_JELLYFIN_DIRECT_OFF)));
        }
        assert!(require_jellyfin_direct().is_ok());
    }
}
