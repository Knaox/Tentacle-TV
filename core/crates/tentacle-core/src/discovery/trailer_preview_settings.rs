//! Les RÉGLAGES d'appareil de l'aperçu au survol, tels que l'ancien web les garde
//! (`previewSettings.ts` : clés qui traversent le stockage, jamais renommées) — l'aperçu
//! allumé ou non (`"1"` / `"0"`, allumé par défaut), le délai choisi — et les TEMPS qui en
//! découlent pour la machine (`trailerPreviewTimingFor`).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::preview::timing::{PreviewProfile, PreviewTiming, profile_timing};
use crate::context::CoreContext;

pub const TRAILER_PREVIEWS_KEY: &str = "tentacle_trailer_previews";
pub const TRAILER_PREVIEW_DELAY_KEY: &str = "tentacle_trailer_preview_delay";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DiscoveryTrailerPreviewSettings")]
pub struct TrailerPreviewSettings {
    pub enabled: bool,
    pub timing: PreviewTiming,
}

/// Le drapeau tel que gardé (`deviceFlag.ts`) ; une valeur inconnue vaut le défaut (allumé).
pub fn flag_of(raw: Option<&str>) -> bool {
    !matches!(raw.map(str::trim), Some("0" | "false"))
}

/// Les réglages lus d'après les valeurs gardées (règle pure).
pub fn settings_of(enabled: Option<&str>, delay: Option<&str>) -> TrailerPreviewSettings {
    let delay = delay.map_or(Value::Null, |text| Value::from(text.trim()));
    TrailerPreviewSettings {
        enabled: flag_of(enabled),
        timing: profile_timing(PreviewProfile::Web, &delay),
    }
}

/// Les réglages de cet appareil (un stockage illisible : les défauts).
pub async fn trailer_preview_settings(context: &CoreContext) -> TrailerPreviewSettings {
    let store = &context.services.store;
    let enabled = store.get(TRAILER_PREVIEWS_KEY).await.ok().flatten();
    let delay = store.get(TRAILER_PREVIEW_DELAY_KEY).await.ok().flatten();
    settings_of(enabled.as_deref(), delay.as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn previews_are_on_unless_turned_off() {
        assert!(flag_of(None));
        assert!(flag_of(Some("1")));
        assert!(flag_of(Some("x")));
        assert!(!flag_of(Some("0")));
        assert!(!flag_of(Some("false")));
    }

    #[test]
    fn the_delay_chosen_moves_the_reveal_and_keeps_the_floor() {
        let default = settings_of(None, None);
        assert_eq!(default.timing.reveal_ms, 800.0);
        let slow = settings_of(Some("1"), Some("2000"));
        assert_eq!(slow.timing.reveal_ms, 2000.0);
        assert!(slow.timing.intent_ms >= default.timing.intent_ms);
        // Une valeur hors des choix offerts : le défaut.
        assert_eq!(settings_of(None, Some("1234")).timing.reveal_ms, 800.0);
    }
}
