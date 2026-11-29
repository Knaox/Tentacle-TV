//! « ÉCONOMIE DE DONNÉES » — un réglage de l'APPAREIL (`tentacle_data_saver` : `auto`, `on`, `off`), et ce
//! qu'il vaut : portage de `apps/web/src/offline/dataSaver.ts` (`read`, `resolveDataSaver`), que le bureau
//! GPUI gardait sans jamais l'appliquer (audit H-10). `auto` (le défaut, ou toute valeur inconnue) suit la
//! qualité du lien mesurée par l'hôte ; `on` / `off` tranchent.

/// ⚠️ Traverse le stockage : jamais renommée.
pub const DATA_SAVER_STORAGE_KEY: &str = "tentacle_data_saver";

/// Le réglage gardé → l'économie de données est-elle en vigueur ? `slow_link` : le lien est lent
/// (l'hôte le mesure ; faux s'il n'en sait rien).
pub fn resolve_data_saver(stored: Option<&str>, slow_link: bool) -> bool {
    match stored {
        Some("on") => true,
        Some("off") => false,
        _ => slow_link,
    }
}

#[cfg(test)]
mod tests {
    use super::resolve_data_saver;
    use crate::parity;

    #[test]
    fn the_setting_resolves_like_the_web() {
        let cases = parity::load::<(Option<String>, bool), bool>("accounts/dataSaver.cases.json");
        assert!(cases.len() >= 8);
        for case in cases {
            let (stored, slow) = case.input;
            assert_eq!(
                resolve_data_saver(stored.as_deref(), slow),
                case.expected,
                "{}",
                case.name
            );
        }
    }
}
