//! DES MORCEAUX du modèle de la fiche (`view`) : ses personnes, ses versions, l'état de ses bascules.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::view::{CAST_MAX, FichePerson, FicheView};
use super::view_images::person_url;
use crate::library::remote::fetch::Remote;

fn text(value: &Value, field: &str) -> Option<String> {
    let text = value.get(field).and_then(Value::as_str)?.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

/// L'état des trois bascules d'un titre ; `null` : pas encore su, jamais « non ».
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TitleStates {
    pub watchlist: Option<bool>,
    pub favorite: Option<bool>,
    pub played: Option<bool>,
}

impl TitleStates {
    pub(super) fn of(view: &FicheView) -> Self {
        let own = view.kind != "Episode";
        Self {
            watchlist: own.then_some(view.user_data.watchlist),
            favorite: own.then_some(view.user_data.favorite),
            played: Some(view.user_data.played),
        }
    }
}

/// Les versions d'un film ou d'un épisode (`DetailVersionPicker`) ; une série n'en a pas.
pub(super) fn versions_of(item: &Value) -> (Vec<crate::playback::quality::MediaVersion>, Option<String>) {
    let sources: Option<Vec<crate::playback::quality::MediaVersionSource>> = item
        .get("MediaSources")
        .and_then(|sources| serde_json::from_value(sources.clone()).ok());
    let versions = crate::playback::quality::media_versions(sources.as_deref());
    let first = sources
        .and_then(|sources| sources.into_iter().next())
        .map(|source| source.id);
    let default = first.filter(|_| !versions.is_empty());
    (versions, default)
}

pub(super) fn people(remote: &Remote, item: &Value) -> Vec<FichePerson> {
    item.get("People")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|person| {
                    let id = text(person, "Id")?;
                    Some(FichePerson {
                        name: text(person, "Name")?,
                        role: text(person, "Role"),
                        kind: text(person, "Type"),
                        image_url: person_url(remote, &id, text(person, "PrimaryImageTag").as_deref()),
                        id,
                    })
                })
                .take(CAST_MAX)
                .collect()
        })
        .unwrap_or_default()
}
