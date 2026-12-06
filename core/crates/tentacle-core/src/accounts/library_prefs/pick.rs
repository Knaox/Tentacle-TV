//! LA PRÉFÉRENCE QU'UNE LECTURE LOCALE APPLIQUE — règle pure, portage de `localTrackPrefFor`
//! (`apps/web/src/offline/seriesTrackPref.ts`) et de `prefForLibrary` (`localTrackPrefs.ts`).
//!
//! Un titre gardé se lit sans interroger le serveur, en ligne comme hors ligne : la préférence se
//! prend dans la copie de l'appareil. La série d'abord (« Appliquer à cette série » : sa ligne,
//! à l'identifiant EXACT), puis le choix propre au contenu, puis la bibliothèque (identifiants
//! comparés sans tirets ni casse), sinon — instance à un seul usage — l'unique préférence de
//! bibliothèque. Ce repli ne prend jamais la ligne d'une série pour celle d'une bibliothèque
//! quand l'appareil connaît ses bibliothèques.

use serde::{Deserialize, Serialize};

use super::LibraryPreference;
use super::queue::TrackValues;

/// Les langues retenues pour UN contenu (`GET /api/preferences/items`). ⚠️ Rangé sur l'appareil.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemTrackPref {
    pub item_id: String,
    #[serde(flatten)]
    pub values: TrackValues,
}

/// Ce qu'on sait du titre lu.
#[derive(Clone, Copy, Debug, Default)]
pub struct LocalTitle<'a> {
    pub item_id: &'a str,
    pub series_id: Option<&'a str>,
    pub library_id: Option<&'a str>,
}

fn normalized(id: &str) -> String {
    id.replace('-', "").to_lowercase()
}

/// `prefs` : les préférences en vigueur sur l'appareil (photo + gestes en attente) ;
/// `libraries` : les bibliothèques connues (vide : inconnues).
pub fn local_pref_for(
    prefs: &[LibraryPreference],
    items: &[ItemTrackPref],
    libraries: &[String],
    title: LocalTitle<'_>,
) -> Option<TrackValues> {
    let series = title.series_id.filter(|id| !id.is_empty()).and_then(|series| {
        prefs
            .iter()
            .find(|pref| normalized(&pref.library_id) == normalized(series))
    });
    if let Some(series) = series {
        return Some(TrackValues::from(series));
    }
    if let Some(item) = items.iter().find(|item| item.item_id == title.item_id) {
        return Some(item.values.clone());
    }
    if let Some(library) = title.library_id.filter(|id| !id.is_empty()) {
        let wanted = normalized(library);
        if let Some(found) = prefs.iter().find(|pref| normalized(&pref.library_id) == wanted) {
            return Some(TrackValues::from(found));
        }
    }
    let known = |pref: &&LibraryPreference| {
        libraries.is_empty()
            || libraries
                .iter()
                .any(|library| normalized(library) == normalized(&pref.library_id))
    };
    let mut candidates = prefs.iter().filter(known);
    match (candidates.next(), candidates.next()) {
        (Some(only), None) => Some(TrackValues::from(only)),
        _ => None,
    }
}
