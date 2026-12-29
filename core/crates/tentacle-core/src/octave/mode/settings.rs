//! Les réglages de l'APPAREIL (jamais du compte) — `octaveDeviceSettings.ts`
//! et `octaveLaunchPin.ts`. Un défaut n'est jamais une réécriture : seule une
//! clé ABSENTE prend le défaut, un choix écrit reste le sien.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::startup::parse_octave_startup;
use super::{
    OCTAVE_AUTOSYNC_KEY, OCTAVE_LIQUID_GLASS_KEY, OCTAVE_MODE_KEY, OCTAVE_SKIP_LAUNCH_PIN_KEY, OCTAVE_STARTUP_KEY,
    OCTAVE_THEME_KEY,
};
use crate::octave::pages::crossfade::{CROSSFADE_STORAGE_KEY, sanitize_crossfade_ms};

/// Un réglage de l'appareil à ÉCRIRE (les Réglages d'Octave de l'interface Dioxus) : les mêmes clés et les
/// mêmes valeurs que l'ancien web et le mobile (`octaveSettings.ts`), à l'octet près.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "setting", content = "value", rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveDeviceSettingWrite")]
pub enum DeviceSettingWrite {
    /// `same` · `light` · `dark` (autre chose : `same`).
    Theme(String),
    LiquidGlass(bool),
    AutoSync(bool),
    SkipLaunchPin(bool),
    /// `last` · `octave` · `tentacle` ; le défaut (`last`) efface la clé.
    Startup(String),
    /// « Transition douce » : la durée du fondu en ms (0 : coupée ; sinon 2 à 12 s). Toujours écrite :
    /// un appareil qui n'a rien choisi l'a ALLUMÉE, « 0 » est le choix de la couper.
    Crossfade(u32),
    /// Le tri des albums de la bibliothèque : `recent` · `name` · `year` (autre chose : `recent`).
    AlbumSort(String),
    /// Le repère de la PREMIÈRE visite d'Octave a été montré (`firstVisitHint.ts`) : « 1 », une fois par appareil.
    IntroSeen(bool),
    /// La DERNIÈRE playlist où l'on a ajouté un titre (`lastPlaylist.ts`) : la cible du « + » ; vide : effacée.
    LastPlaylist(String),
    /// « Lecture continue » (M-17) : allumée par défaut (la clé s'efface), « 0 » la coupe.
    Continuous(bool),
    /// Le mode où l'on est (téléphone) : « 1 » dans Octave, la clé s'efface dans les films.
    Mode(bool),
}

impl DeviceSettingWrite {
    /// La clé, et ce qui s'y écrit ; `None` : la clé s'efface (le défaut ne s'écrit pas).
    pub fn entry(&self) -> (&'static str, Option<String>) {
        // Allumé est le défaut : la clé s'efface ; seul « 0 » coupe (`onOffWrite` du mobile).
        let on_off = |on: bool| (!on).then(|| "0".to_owned());
        match self {
            Self::Theme(theme) => (OCTAVE_THEME_KEY, Some(sanitize_octave_theme(Some(theme)).to_owned())),
            Self::LiquidGlass(on) => (OCTAVE_LIQUID_GLASS_KEY, Some(on.to_string())),
            Self::AutoSync(on) => (OCTAVE_AUTOSYNC_KEY, on_off(*on)),
            Self::SkipLaunchPin(on) => (OCTAVE_SKIP_LAUNCH_PIN_KEY, on_off(*on)),
            Self::Startup(choice) => match parse_octave_startup(Some(choice)) {
                "last" => (OCTAVE_STARTUP_KEY, None),
                kept => (OCTAVE_STARTUP_KEY, Some(kept.to_owned())),
            },
            Self::Crossfade(ms) => (
                CROSSFADE_STORAGE_KEY,
                Some(sanitize_crossfade_ms(f64::from(*ms)).to_string()),
            ),
            Self::AlbumSort(sort) => (LIBRARY_ALBUM_SORT_KEY, Some(parse_album_sort(Some(sort)).to_owned())),
            Self::IntroSeen(seen) => (FIRST_VISIT_HINT_KEY, seen.then(|| "1".to_owned())),
            Self::LastPlaylist(id) => (LAST_PLAYLIST_KEY, last_playlist_of(Some(id)).map(str::to_owned)),
            Self::Continuous(on) => (crate::octave::continuation::CONTINUOUS_KEY, on_off(*on)),
            Self::Mode(octave) => (OCTAVE_MODE_KEY, octave.then(|| "1".to_owned())),
        }
    }
}

/// Le repère de la première visite, déjà montré sur cet appareil (`FIRST_VISIT_HINT_KEY`). ⚠️ Traverse le
/// stockage : jamais renommée.
pub const FIRST_VISIT_HINT_KEY: &str = "tentacle_octave_intro_seen";

/// La dernière playlist utilisée sur cet appareil (`LAST_PLAYLIST_KEY` d'api-client). ⚠️ Traverse le stockage :
/// jamais renommée.
pub const LAST_PLAYLIST_KEY: &str = "tentacle_octave_last_playlist";

/// La dernière playlist gardée : un identifiant, jamais une chaîne vide.
pub fn last_playlist_of(raw: Option<&str>) -> Option<&str> {
    raw.map(str::trim).filter(|id| !id.is_empty())
}

/// La clé du tri des albums de la bibliothèque (`LIBRARY_ALBUM_SORT_KEY`). ⚠️ Traverse le stockage : jamais renommée.
pub const LIBRARY_ALBUM_SORT_KEY: &str = "tentacle_octave_album_sort";

/// Le tri des albums gardé (`parseAlbumSort`) : `recent` pour une valeur absente ou inconnue.
pub fn parse_album_sort(raw: Option<&str>) -> &'static str {
    match raw {
        Some("name") => "name",
        Some("year") => "year",
        _ => "recent",
    }
}

/// « Apparence d'Octave » : `same` (comme Tentacle, le défaut) · `light` · `dark`.
pub fn sanitize_octave_theme(raw: Option<&str>) -> &'static str {
    match raw {
        Some("light") => "light",
        Some("dark") => "dark",
        _ => "same",
    }
}

/// « Liquid Glass dans Octave » : absent, la valeur de Tentacle.
pub fn octave_liquid_glass_of(own: Option<&str>, tentacle: bool) -> bool {
    own.map_or(tentacle, |own| own == "true")
}

/// « Tenir à jour les playlists gardées sur cet appareil » : ALLUMÉ par
/// défaut — seul « 0 » le coupe.
pub fn octave_auto_sync_on(raw: Option<&str>) -> bool {
    raw != Some("0")
}

/// « Ne pas demander le code PIN au démarrage » : ALLUMÉ par défaut, seul « 0 » le coupe.
pub fn octave_skip_launch_pin_on(raw: Option<&str>) -> bool {
    raw != Some("0")
}

/// La porte doit-elle se passer de « Qui regarde ? » proposé d'office ? Une
/// app rouverte EN OCTAVE, réglage allumé, revient dans l'identité qu'elle
/// garde ; une session de profil que le serveur a CLOSE (`request_pending`)
/// ramène toujours « Qui regarde ? ».
pub fn octave_launch_skips_picker(in_octave: bool, skip_pin: bool, request_pending: bool) -> bool {
    in_octave && skip_pin && !request_pending
}

/// `asked` (l'administration propose l'écran d'office) vu par un lancement en
/// Octave réglage allumé : non.
pub fn octave_launch_asked(asked: bool, in_octave: bool, skip_pin: bool, request_pending: bool) -> bool {
    !octave_launch_skips_picker(in_octave, skip_pin, request_pending) && asked
}
