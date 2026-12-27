//! Les RÉGLAGES DE L'APPAREIL du mode Octave (`tentacle_octave_*`), tels
//! qu'ils traversent la porte : lus — et écrits — par le stockage de l'hôte.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::mode::stored;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::octave::mode::settings::{
    DeviceSettingWrite, FIRST_VISIT_HINT_KEY, LAST_PLAYLIST_KEY, LIBRARY_ALBUM_SORT_KEY, last_playlist_of,
    octave_auto_sync_on, octave_launch_asked, octave_launch_skips_picker, octave_liquid_glass_of,
    octave_skip_launch_pin_on, parse_album_sort, sanitize_octave_theme,
};
use crate::octave::mode::startup::parse_octave_startup;
use crate::octave::mode::{
    OCTAVE_AUTOSYNC_KEY, OCTAVE_LAUNCH_MIRROR_KEY, OCTAVE_LIQUID_GLASS_KEY, OCTAVE_MODE_KEY, OCTAVE_ORDER_OUTBOX_KEY,
    OCTAVE_PAGE_KEY, OCTAVE_SKIP_LAUNCH_PIN_KEY, OCTAVE_STARTUP_KEY, OCTAVE_THEME_KEY,
};
use crate::octave::pages::crossfade::{CROSSFADE_STORAGE_KEY, stored_crossfade_ms};

/// Les réglages de l'appareil : lus par le stockage de l'hôte.
#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export, export_to = "octave/")]
pub struct DeviceSettingsAsk {
    /// Le réglage Liquid Glass de Tentacle (ce que vaut Octave sans choix à lui).
    pub tentacle_liquid_glass: bool,
    /// L'application s'ouvre dans Octave.
    pub in_octave: bool,
    /// Une session de profil a pris fin (le serveur l'a dit).
    pub request_pending: bool,
    /// L'administration propose « Qui regarde ? » d'office.
    pub asked: bool,
    /// Un réglage à écrire d'abord (les Réglages d'Octave) ; la réponse dit l'état après.
    #[ts(optional)]
    pub set: Option<DeviceSettingWrite>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct DeviceSettingsTold {
    /// « same », « light » ou « dark ».
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub theme: crate::wire::FixedStr,
    pub liquid_glass: bool,
    pub auto_sync: bool,
    pub skip_launch_pin: bool,
    /// « Au démarrage, ouvrir » : `last` · `octave` · `tentacle`.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub startup: crate::wire::FixedStr,
    /// « Transition douce » : la durée du fondu en ms (0 : coupée) ; rien de choisi : allumée, 5 s.
    pub crossfade_ms: f64,
    /// Le tri des albums de la bibliothèque : `recent` · `name` · `year`.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub album_sort: crate::wire::FixedStr,
    /// Le repère de la première visite d'Octave a déjà été montré sur cet appareil.
    pub intro_seen: bool,
    /// « Lecture continue » : à la fin d'une file, des titres suggérés s'enchaînent.
    pub continuous: bool,
    /// La dernière playlist où l'on a ajouté un titre (la cible du « + »), ou rien.
    pub last_playlist: Option<String>,
    /// La porte se passe de « Qui regarde ? » proposé d'office.
    pub launch_skips_picker: bool,
    /// `asked`, vu par ce lancement.
    pub launch_asked: bool,
    /// Les clés de stockage de l'appareil — jamais renommées.
    pub keys: DeviceSettingsKeys,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct DeviceSettingsKeys {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub mode: crate::wire::FixedStr,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub startup: crate::wire::FixedStr,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub launch_mirror: crate::wire::FixedStr,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub page: crate::wire::FixedStr,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub theme: crate::wire::FixedStr,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub liquid_glass: crate::wire::FixedStr,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub auto_sync: crate::wire::FixedStr,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub skip_launch_pin: crate::wire::FixedStr,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub order_outbox: crate::wire::FixedStr,
}

pub async fn device_settings(context: &CoreContext, ask: &DeviceSettingsAsk) -> Result<DeviceSettingsTold, Refusal> {
    if let Some(write) = &ask.set {
        let store = &context.services.store;
        let written = match write.entry() {
            (key, Some(value)) => store.set(key, &value).await,
            (key, None) => store.remove(key).await,
        };
        written.map_err(|error| Refusal(error.code()))?;
        if let DeviceSettingWrite::Crossfade(ms) = write {
            crate::octave::listening::settings::crossfade_changed(context, f64::from(*ms));
        }
        // « Lecture continue » coupée : les suggestions encore à lire quittent la file (S1205).
        if let DeviceSettingWrite::Continuous(on) = write {
            crate::octave::continuation::run::setting_changed(context, *on);
        }
    }
    let theme = stored(context, OCTAVE_THEME_KEY).await?;
    let liquid_glass = stored(context, OCTAVE_LIQUID_GLASS_KEY).await?;
    let auto_sync = stored(context, OCTAVE_AUTOSYNC_KEY).await?;
    let skip_launch_pin = octave_skip_launch_pin_on(stored(context, OCTAVE_SKIP_LAUNCH_PIN_KEY).await?.as_deref());
    let startup = parse_octave_startup(stored(context, OCTAVE_STARTUP_KEY).await?.as_deref());
    Ok(DeviceSettingsTold {
        theme: sanitize_octave_theme(theme.as_deref()),
        liquid_glass: octave_liquid_glass_of(liquid_glass.as_deref(), ask.tentacle_liquid_glass),
        auto_sync: octave_auto_sync_on(auto_sync.as_deref()),
        skip_launch_pin,
        startup,
        crossfade_ms: stored_crossfade_ms(stored(context, CROSSFADE_STORAGE_KEY).await?.as_deref()),
        album_sort: parse_album_sort(stored(context, LIBRARY_ALBUM_SORT_KEY).await?.as_deref()),
        intro_seen: stored(context, FIRST_VISIT_HINT_KEY).await?.as_deref() == Some("1"),
        continuous: crate::octave::continuation::run::continuous_on(context).await,
        last_playlist: last_playlist_of(stored(context, LAST_PLAYLIST_KEY).await?.as_deref()).map(str::to_owned),
        launch_skips_picker: octave_launch_skips_picker(ask.in_octave, skip_launch_pin, ask.request_pending),
        launch_asked: octave_launch_asked(ask.asked, ask.in_octave, skip_launch_pin, ask.request_pending),
        keys: DeviceSettingsKeys {
            mode: OCTAVE_MODE_KEY,
            startup: OCTAVE_STARTUP_KEY,
            launch_mirror: OCTAVE_LAUNCH_MIRROR_KEY,
            page: OCTAVE_PAGE_KEY,
            theme: OCTAVE_THEME_KEY,
            liquid_glass: OCTAVE_LIQUID_GLASS_KEY,
            auto_sync: OCTAVE_AUTOSYNC_KEY,
            skip_launch_pin: OCTAVE_SKIP_LAUNCH_PIN_KEY,
            order_outbox: OCTAVE_ORDER_OUTBOX_KEY,
        },
    })
}
