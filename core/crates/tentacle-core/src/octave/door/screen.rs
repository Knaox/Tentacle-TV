//! Sur la porte : deux règles que les écrans d'Octave lisent en dessinant — les bornes de la
//! transition douce, et la place des suggestions dans une playlist affichée.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::octave::continuation::enrich::{Placed, SUGGESTION_FIELD, place};
use crate::octave::pages::crossfade::{CROSSFADE_DEFAULT_MS, CROSSFADE_MAX_S, CROSSFADE_MIN_S, CROSSFADE_STORAGE_KEY};

/// Le réglage de la transition douce : 0 (coupée), sinon de `minS` à `maxS` secondes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct CrossfadeLimits {
    pub min_s: i64,
    pub max_s: i64,
    /// Un appareil qui n'a rien choisi.
    pub default_ms: f64,
    /// ⚠️ Traverse le stockage : jamais renommée (`deviceSettings` lit et écrit la valeur).
    pub storage_key: String,
}

pub fn crossfade_limits() -> CrossfadeLimits {
    CrossfadeLimits {
        min_s: CROSSFADE_MIN_S,
        max_s: CROSSFADE_MAX_S,
        default_ms: CROSSFADE_DEFAULT_MS,
        storage_key: CROSSFADE_STORAGE_KEY.to_owned(),
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct PlaceSuggestionsAsk {
    /// Les clés des titres, dans l'ordre où la playlist les montre.
    pub entry_keys: Vec<String>,
    /// L'ancre de chaque suggestion : la clé du titre qu'elle suit ; `null` : en tête.
    pub anchors: Vec<Option<String>>,
}

/// Une ligne de la playlist affichée, par son rang dans la liste d'où elle vient.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", content = "index", rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub enum PlacedRow {
    Entry(usize),
    Suggestion(usize),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct PlacedSuggestions {
    pub rows: Vec<PlacedRow>,
    /// Le champ d'un titre qui porte l'identifiant de sa suggestion, jusque dans la file.
    pub field: String,
}

pub fn place_suggestions(ask: &PlaceSuggestionsAsk) -> PlacedSuggestions {
    let keys: Vec<&str> = ask.entry_keys.iter().map(String::as_str).collect();
    let anchors: Vec<Option<&str>> = ask.anchors.iter().map(Option::as_deref).collect();
    PlacedSuggestions {
        rows: place(&keys, &anchors)
            .into_iter()
            .map(|row| match row {
                Placed::Entry(index) => PlacedRow::Entry(index),
                Placed::Suggestion(index) => PlacedRow::Suggestion(index),
            })
            .collect(),
        field: SUGGESTION_FIELD.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::host::testing::TestHost;

    #[test]
    fn the_crossfade_says_its_bounds_and_its_key() {
        let reply = TestHost::new().ask(json!({ "domain": "octave", "type": "crossfadeLimits" }));
        assert_eq!(
            reply["data"],
            json!({ "minS": 2, "maxS": 12, "defaultMs": 5000.0, "storageKey": "tentacle_octave_crossfade" }),
            "{reply}"
        );
    }

    #[test]
    fn the_continuous_playback_is_read_back_with_the_other_settings() {
        let host = TestHost::new();
        let settings = |set: serde_json::Value| {
            let mut ask = json!({ "domain": "octave", "type": "deviceSettings", "tentacleLiquidGlass": false,
                "inOctave": false, "requestPending": false, "asked": false });
            if !set.is_null() {
                ask["set"] = set;
            }
            host.ask(ask)["data"]["continuous"].clone()
        };
        assert_eq!(settings(json!(null)), json!(true), "rien de gardé : allumée");
        assert_eq!(
            settings(json!({ "setting": "continuous", "value": false })),
            json!(false)
        );
        assert_eq!(settings(json!(null)), json!(false));
    }

    #[test]
    fn a_suggestion_follows_its_anchor() {
        let reply = TestHost::new().ask(json!({ "domain": "octave", "type": "placeSuggestions",
            "entryKeys": ["a", "b"], "anchors": ["a", null, "inconnue"] }));
        let row = |kind: &str, index: u8| json!({ "kind": kind, "index": index });
        assert_eq!(
            reply["data"],
            json!({ "field": "enrichSuggestionId", "rows": [row("suggestion", 1), row("entry", 0),
                row("suggestion", 0), row("entry", 1), row("suggestion", 2)] }),
            "{reply}"
        );
    }
}
