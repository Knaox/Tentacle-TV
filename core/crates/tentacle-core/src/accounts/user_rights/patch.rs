//! La validation STRICTE d'un correctif de droits — pendant de
//! `userRightsPatch.ts`. Une règle pure, la même pour l'administration (ne pas
//! offrir un geste voué au refus) et pour le serveur (qui la rejoue toujours).
//! Rien n'est deviné ni corrigé en silence : une clé inconnue, un type faux,
//! une valeur hors bornes refusent le correctif ENTIER.
//!
//! Écart ASSUMÉ avec le TypeScript : l'ORDRE des clés refusées. JavaScript
//! les rend dans l'ordre du corps reçu ; un objet JSON n'a pas d'ordre dans
//! le cœur, qui les rend dans l'ordre du contrat. Aucun client n'en dépend
//! (ils cherchent une clé dans la liste).

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use ts_rs::TS;

use super::contract::{
    ACCESS_SCHEDULE_DAYS, UNRATED_ITEM_TYPES, USER_RIGHTS_FIELDS, UserRightsField, UserRightsKind, user_rights_field,
};
use crate::text::js_trim;

/// Au plus, par liste (étiquettes, bibliothèques, plages).
pub const USER_RIGHTS_LIST_MAX: usize = 500;
/// Une étiquette : 1 à 200 caractères, sans saut de ligne.
pub const USER_RIGHTS_TAG_MAX: usize = 200;

/// Ce que donne la lecture d'un correctif.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(untagged)]
#[ts(export)]
pub enum PatchParse {
    Accepted {
        ok: bool,
        #[ts(type = "Record<string, unknown>")]
        patch: Map<String, Value>,
    },
    Refused {
        ok: bool,
        /// Les CLÉS refusées (jamais une valeur) ; vide : le corps lui-même.
        #[serde(deserialize_with = "crate::wire::fixed")]
        fields: Vec<&'static str>,
    },
}

fn refused(fields: Vec<&'static str>) -> PatchParse {
    PatchParse::Refused { ok: false, fields }
}

/// Un identifiant Jellyfin, sans tirets, en minuscules (Jellyfin mêle les deux formes).
pub fn normalize_jellyfin_id(id: &str) -> String {
    id.replace('-', "").to_lowercase()
}

fn is_guid(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

fn unique(values: Vec<String>) -> Vec<String> {
    let mut kept: Vec<String> = Vec::with_capacity(values.len());
    for value in values {
        if !kept.contains(&value) {
            kept.push(value);
        }
    }
    kept
}

fn parse_schedule(value: &Value) -> Option<Value> {
    let entry = value.as_object()?;
    if entry
        .keys()
        .any(|key| !matches!(key.as_str(), "dayOfWeek" | "startHour" | "endHour"))
    {
        return None;
    }
    let day = entry
        .get("dayOfWeek")?
        .as_str()
        .filter(|day| ACCESS_SCHEDULE_DAYS.contains(day))?;
    let (start, end) = (entry.get("startHour")?, entry.get("endHour")?);
    let (from, to) = (start.as_f64()?, end.as_f64()?);
    if from < 0.0 || to > 24.0 || from >= to {
        return None;
    }
    Some(json!({ "dayOfWeek": day, "startHour": start, "endHour": end }))
}

/// Une liste de textes bornée ; rien si ce n'en est pas une.
pub(super) fn strings(value: &Value, max: Option<usize>) -> Option<Vec<&str>> {
    let list = value
        .as_array()
        .filter(|list| max.is_none_or(|max| list.len() <= max))?;
    list.iter().map(Value::as_str).collect()
}

/// La valeur d'UN champ, validée et mise en forme ; rien : refusée.
fn parse_value(spec: &UserRightsField, value: &Value) -> Option<Value> {
    match spec.kind {
        UserRightsKind::Boolean => value.is_boolean().then(|| value.clone()),
        UserRightsKind::Integer => {
            if value.is_null() {
                return (spec.nullable == Some(true)).then_some(Value::Null);
            }
            let number = value.as_f64().filter(|number| number.fract() == 0.0)?;
            // Les bornes tiennent dans un flottant : la conversion est exacte.
            #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
            let within =
                spec.min.is_none_or(|min| number >= min as f64) && spec.max.is_none_or(|max| number <= max as f64);
            #[allow(clippy::cast_possible_truncation)]
            within.then(|| json!(number as i64))
        }
        UserRightsKind::Enum => {
            let text = value.as_str()?;
            spec.values
                .is_some_and(|values| values.contains(&text))
                .then(|| value.clone())
        }
        UserRightsKind::StringList => {
            let list = value.as_array().filter(|list| list.len() <= USER_RIGHTS_LIST_MAX)?;
            // Ce qui n'est pas un texte vaut une étiquette vide : refusée plus bas.
            let tags: Vec<String> = list
                .iter()
                .map(|tag| js_trim(tag.as_str().unwrap_or("")).to_owned())
                .collect();
            let wrong = |tag: &String| {
                tag.is_empty() || tag.encode_utf16().count() > USER_RIGHTS_TAG_MAX || tag.contains(['\r', '\n'])
            };
            (!tags.iter().any(wrong)).then(|| json!(unique(tags)))
        }
        UserRightsKind::FolderList => {
            let ids: Vec<String> = strings(value, Some(USER_RIGHTS_LIST_MAX))?
                .into_iter()
                .map(normalize_jellyfin_id)
                .collect();
            ids.iter().all(|id| is_guid(id)).then(|| json!(unique(ids)))
        }
        UserRightsKind::UnratedList => {
            let items = strings(value, None)?;
            let known = items.iter().all(|item| UNRATED_ITEM_TYPES.contains(item));
            known.then(|| json!(unique(items.into_iter().map(str::to_owned).collect())))
        }
        UserRightsKind::Schedules => {
            let list = value.as_array().filter(|list| list.len() <= USER_RIGHTS_LIST_MAX)?;
            list.iter()
                .map(parse_schedule)
                .collect::<Option<Vec<Value>>>()
                .map(Value::Array)
        }
    }
}

/// Le correctif tel qu'il arrive (corps JSON) : objet, au moins une clé, toutes connues et valides.
pub fn parse_user_rights_patch(body: &Value) -> PatchParse {
    let Some(entries) = body.as_object().filter(|entries| !entries.is_empty()) else {
        return refused(Vec::new());
    };
    // Une clé inconnue refuse tout, sans être nommée : elle ne sort pas du contrat.
    if entries.keys().any(|key| user_rights_field(key).is_none()) {
        return refused(Vec::new());
    }
    let mut patch = Map::new();
    let mut fields = Vec::new();
    for spec in &USER_RIGHTS_FIELDS {
        let Some(value) = entries.get(spec.key) else { continue };
        match parse_value(spec, value) {
            Some(parsed) => {
                patch.insert(spec.key.to_owned(), parsed);
            }
            None => fields.push(spec.key),
        }
    }
    if fields.is_empty() {
        PatchParse::Accepted { ok: true, patch }
    } else {
        refused(fields)
    }
}
