//! Le MODE Octave (Tentacle TV / Octave) — `octave/mode/`, `octaveDeviceSettings.ts`
//! et `octaveLaunchPin.ts` : dans quel mode l'application s'ouvre, ce qui
//! l'éteint, la page gardée, les onglets, les adresses, les réglages de l'appareil.
//!
//! ⚠️ Les clés de stockage traversent le disque de l'utilisateur : elles ne se
//! renomment JAMAIS (`tentacle_octave_*`).
//!
//! Pas porté ici : `octaveGateOutcome` / `octaveGateStep` (ce que devient
//! « Qui regarde ? » sur un lancement en Octave) — ils s'appuient sur la règle
//! du sélecteur de la Famille (`pickerLaunch`), qui appartient à l'axe 4.

pub mod launch;
pub mod now;
pub mod page;
pub mod paths;
pub mod scope;
pub mod settings;
pub mod startup;
pub mod stay;

#[cfg(test)]
mod now_tests;
#[cfg(test)]
mod tests;

/// Le mode où l'on est (« 1 » : Octave), gardé en quittant.
pub const OCTAVE_MODE_KEY: &str = "tentacle_octave_mode";
/// « Au démarrage, ouvrir » : `last` | `octave` | `tentacle` (absent : `last`).
pub const OCTAVE_STARTUP_KEY: &str = "tentacle_octave_startup";
/// Le miroir de la disponibilité d'Octave, par serveur et par compte.
pub const OCTAVE_LAUNCH_MIRROR_KEY: &str = "tentacle_octave_launch";
/// La page d'Octave où l'on était en quittant.
pub const OCTAVE_PAGE_KEY: &str = "tentacle_octave_page";
/// « Apparence d'Octave » : `same` · `light` · `dark`.
pub const OCTAVE_THEME_KEY: &str = "tentacle_octave_theme";
/// « Liquid Glass dans Octave ».
pub const OCTAVE_LIQUID_GLASS_KEY: &str = "tentacle_octave_liquid_glass";
/// « Tenir à jour les playlists gardées sur cet appareil ».
pub const OCTAVE_AUTOSYNC_KEY: &str = "tentacle_octave_offline_autosync";
/// « Ne pas demander le code PIN au démarrage ».
pub const OCTAVE_SKIP_LAUNCH_PIN_KEY: &str = "tentacle_octave_skip_launch_pin";
/// La file d'envoi des ordres changés sans réseau (`lists/order_outbox.rs`).
pub const OCTAVE_ORDER_OUTBOX_KEY: &str = "tentacle_octave_order_outbox";
