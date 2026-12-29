//! GARDER depuis un téléphone : ce que propose la feuille « Garder hors ligne », et ce qui part en file.
//!
//! - `device` : ce que CET appareil lit sans personne pour transcoder ;
//! - `sheet` : les versions, les titres du lot, les pistes, et ce qu'on y perd ;
//! - `hints` : ce qu'on y perd, en phrases, et les saisons d'une série ;
//! - `versions` : celles qu'il vaut la peine de proposer ;
//! - `choice` : un choix de la feuille, en entrées de la mise en file.
//!
//! Tout est PUR : les titres de Jellyfin entrent, des nombres et des états sortent. Les mots sont à l'app.

pub mod choice;
pub mod device;
pub mod hints;
pub mod sheet;
#[cfg(test)]
mod tests;
mod versions;

use serde_json::Value;

fn text<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str).filter(|text| !text.is_empty())
}

fn whole(value: &Value, key: &str) -> Option<i64> {
    #[allow(clippy::cast_possible_truncation)]
    value.get(key).and_then(Value::as_f64).map(|number| number as i64)
}

fn flag(value: &Value, key: &str) -> bool {
    value.get(key).and_then(Value::as_bool) == Some(true)
}

/// La source qu'on garde : la première, celle que Jellyfin sert d'office.
fn source(item: &Value) -> Option<&Value> {
    item.get("MediaSources")?.as_array()?.first()
}

/// Les pistes d'un genre (« Audio », « Subtitle », « Video »).
fn streams<'a>(item: &'a Value, kind: &'a str) -> impl Iterator<Item = &'a Value> {
    source(item)
        .and_then(|source| source.get("MediaStreams"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(move |stream| text(stream, "Type") == Some(kind))
}

fn codec(stream: &Value) -> String {
    text(stream, "Codec").unwrap_or("").to_lowercase()
}

/// La langue d'une piste, telle que Jellyfin l'écrit (`fra`, `eng`…) : elle traverse une API, elle ne se traduit pas.
fn language(stream: &Value) -> Option<String> {
    text(stream, "Language").map(str::to_lowercase)
}
