//! CE QUE LA RÉSOLUTION EN LIGNE DES PISTES DEMANDE AU SERVEUR (`POST /api/preferences/resolve`),
//! et dans quel ordre — portage de `resolveScopeOf` (`apps/web/src/hooks/trackPrefScope.ts`).
//!
//! Le serveur s'arrête au premier niveau trouvé : le contenu (`itemId`), puis `libraryId`, puis
//! `libraryIds` dans l'ordre d'envoi. Sans série cochée, on lui envoie le contenu, la saison, la
//! série, les ancêtres. « Appliquer à cette série » cochée (la série a SA préférence) : la série
//! l'emporte sur le choix propre à l'épisode et sur la saison — on ne lui envoie qu'elle, sans
//! `itemId`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Les niveaux à interroger. ⚠️ Les noms sont ceux du corps de la route : ils ne se renomment pas.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TrackPrefScope {
    pub library_id: String,
    pub library_ids: Vec<String>,
    /// Absent quand la série l'emporte.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub item_id: Option<String>,
}

/// Ce que la règle lit d'un titre (`Pick<MediaItem, "Id" | "Type" | "SeriesId" | "ParentId">`).
#[derive(Clone, Copy, Debug, Default)]
pub struct ScopedItem<'a> {
    pub id: &'a str,
    pub kind: Option<&'a str>,
    pub series_id: Option<&'a str>,
    pub parent_id: Option<&'a str>,
}

/// La série d'un épisode ; rien pour un film.
pub fn series_id_of<'a>(item: &ScopedItem<'a>) -> Option<&'a str> {
    item.series_id
        .filter(|id| !id.is_empty())
        .filter(|_| item.kind == Some("Episode"))
}

/// `None` : aucun niveau à interroger (le lecteur garde les pistes par défaut). `ancestor_ids` :
/// `GET /Items/{id}/Ancestors`, du parent à la racine ; `series_pref_set` : la série a sa
/// préférence (« Appliquer à cette série »).
pub fn track_pref_scope(
    item: &ScopedItem<'_>,
    ancestor_ids: &[String],
    series_pref_set: bool,
) -> Option<TrackPrefScope> {
    if let Some(series) = series_id_of(item).filter(|_| series_pref_set) {
        return Some(TrackPrefScope {
            library_id: series.to_owned(),
            library_ids: vec![series.to_owned()],
            item_id: None,
        });
    }
    let mut candidates: Vec<String> = Vec::new();
    let listed = [item.parent_id, item.series_id]
        .into_iter()
        .flatten()
        .chain(ancestor_ids.iter().map(String::as_str));
    for id in listed.filter(|id| !id.is_empty()) {
        if !candidates.iter().any(|known| known == id) {
            candidates.push(id.to_owned());
        }
    }
    let first = candidates.first()?.clone();
    Some(TrackPrefScope {
        library_id: first,
        library_ids: candidates,
        item_id: Some(item.id.to_owned()),
    })
}
