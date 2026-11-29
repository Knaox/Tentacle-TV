//! La disposition du rail PAR PROFIL (Apple TV, Android TV) — le format
//! stocké et sa lecture. Pendant de `railProfiles.ts` (tv-core).
//!
//! Stockage : UNE clé fixe, `tentacle_tv_rail_profiles`, un objet
//! `{ [userId]: { masquees, order?, setupDone? } }`. La disposition
//! D'APPAREIL d'avant (`tentacle_webos_rail`, que la LG lit et écrit encore)
//! n'est ni renommée ni réécrite : une identité sans entrée à elle en HÉRITE.
//!
//! ⚠️ `masquees` garde son nom français : c'est une clé du JSON stocké.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::accounts::js_object::{js_object_entries, js_object_text, js_set};

pub const RAIL_PROFILES_STORAGE_KEY: &str = "tentacle_tv_rail_profiles";
/// Le dernier nombre de bibliothèques VU par identité, `{ [userId]: n }`.
pub const RAIL_LIBRARIES_STORAGE_KEY: &str = "tentacle_tv_rail_libraries";
/// La disposition d'appareil d'avant (`railPinning.ts`).
pub const RAIL_STORAGE_KEY: &str = "tentacle_webos_rail";

/// Une disposition : ce qui est masqué et l'ordre choisi (vide = l'ordre par défaut).
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize, TS)]
#[ts(export)]
pub struct RailLayout {
    pub masquees: Vec<String>,
    pub order: Vec<String>,
}

/// L'entrée d'une identité : sa disposition, et sa préconfiguration.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ProfileRailEntry {
    pub masquees: Vec<String>,
    pub order: Vec<String>,
    pub setup_done: bool,
}

impl ProfileRailEntry {
    pub fn layout(&self) -> RailLayout {
        RailLayout {
            masquees: self.masquees.clone(),
            order: self.order.clone(),
        }
    }
}

/// Toutes les entrées connues de cet appareil, par identité, dans l'ordre où
/// JavaScript les parcourt.
pub type ProfileRails = Vec<(String, ProfileRailEntry)>;

/// Les seules chaînes d'une liste ; autre chose qu'une liste : vide.
fn strings_of(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .map(|list| list.iter().filter_map(Value::as_str).map(str::to_owned).collect())
        .unwrap_or_default()
}

/// Une disposition lue d'un JSON quelconque. Abîmée, elle vaut « tout
/// afficher, ordre par défaut » : un rail plein, jamais un rail vide.
pub fn rail_layout_of(value: &Value) -> RailLayout {
    // `typeof [] === "object"` : une liste n'a ni `masquees` ni `order`.
    RailLayout {
        masquees: strings_of(value.get("masquees")),
        order: strings_of(value.get("order")),
    }
}

/// La disposition d'appareil d'avant, telle qu'elle est stockée.
pub fn parse_device_rail(raw: Option<&str>) -> RailLayout {
    raw.filter(|text| !text.is_empty())
        .and_then(|text| serde_json::from_str::<Value>(text).ok())
        .map(|value| rail_layout_of(&value))
        .unwrap_or_default()
}

/// Les entrées par identité. Un JSON illisible vaut « aucune entrée ». Une
/// entrée abîmée vaut une disposition vide ; `setupDone` n'est vrai que s'il
/// l'est explicitement.
pub fn parse_profile_rails(raw: Option<&str>) -> ProfileRails {
    js_object_entries(raw)
        .unwrap_or_default()
        .into_iter()
        .filter(|(user_id, _)| !user_id.is_empty())
        .map(|(user_id, value)| {
            let layout = rail_layout_of(&value);
            let setup_done = value
                .as_object()
                .is_some_and(|fields| fields.get("setupDone") == Some(&Value::Bool(true)));
            (
                user_id,
                ProfileRailEntry {
                    masquees: layout.masquees,
                    order: layout.order,
                    setup_done,
                },
            )
        })
        .collect()
}

/// Le JSON d'une entrée : `order` n'y paraît que s'il dit quelque chose,
/// `setupDone` que s'il est vrai — la forme la plus courte.
fn entry_text(masquees: &[String], order: &[String], setup_done: bool) -> String {
    let mut text = format!("{{\"masquees\":{}", Value::from(masquees.to_vec()));
    if !order.is_empty() {
        text.push_str(&format!(",\"order\":{}", Value::from(order.to_vec())));
    }
    if setup_done {
        text.push_str(",\"setupDone\":true");
    }
    text.push('}');
    text
}

/// Le JSON stocké sous `tentacle_tv_rail_profiles`.
pub fn serialize_profile_rails(rails: &[(String, ProfileRailEntry)]) -> String {
    let mut entries: Vec<(String, String)> = Vec::new();
    for (user_id, entry) in rails {
        js_set(
            &mut entries,
            user_id,
            entry_text(&entry.masquees, &entry.order, entry.setup_done),
        );
    }
    js_object_text(entries)
}

/// Le JSON d'appareil, à l'octet près celui de `railPinning.ts` (la LG le lit).
pub fn serialize_device_rail(layout: &RailLayout) -> String {
    entry_text(&layout.masquees, &layout.order, false)
}

/// L'entrée qu'une identité VOIT : la sienne, sinon la disposition d'appareil
/// héritée — préconfiguration non faite.
pub fn profile_rail_of(rails: &[(String, ProfileRailEntry)], device: &RailLayout, user_id: &str) -> ProfileRailEntry {
    rails.iter().find(|(known, _)| known == user_id).map_or_else(
        || ProfileRailEntry {
            masquees: device.masquees.clone(),
            order: device.order.clone(),
            setup_done: false,
        },
        |(_, entry)| entry.clone(),
    )
}

/// Les nombres de bibliothèques vus ; illisibles ou abîmés : inconnus.
pub fn parse_library_counts(raw: Option<&str>) -> Vec<(String, i64)> {
    js_object_entries(raw)
        .unwrap_or_default()
        .into_iter()
        .filter(|(user_id, _)| !user_id.is_empty())
        .filter_map(|(user_id, value)| Some((user_id, whole_count(&value)?)))
        .collect()
}

/// Un entier positif ou nul (`Number.isInteger(value) && value >= 0`).
fn whole_count(value: &Value) -> Option<i64> {
    let number = value.as_f64()?;
    #[allow(clippy::cast_possible_truncation)]
    (number.fract() == 0.0 && (0.0..=9_007_199_254_740_991.0).contains(&number)).then_some(number as i64)
}

/// Le JSON stocké sous `tentacle_tv_rail_libraries`.
pub fn serialize_library_counts(counts: &[(String, i64)]) -> String {
    let mut entries: Vec<(String, String)> = Vec::new();
    for (user_id, count) in counts {
        js_set(&mut entries, user_id, count.to_string());
    }
    js_object_text(entries)
}

/// Deux entrées identiques (de quoi ne notifier qu'un vrai changement).
pub fn same_profile_rail(a: &ProfileRailEntry, b: &ProfileRailEntry) -> bool {
    a == b
}
