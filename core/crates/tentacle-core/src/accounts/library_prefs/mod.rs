//! LES LANGUES PAR BIBLIOTHÈQUE — `useLibraryPreferences`, `useSetLibraryPreference`,
//! `useDeleteLibraryPreference` (« Langues de lecture par bibliothèque » des Réglages) : pour chaque
//! bibliothèque, la langue audio, celle des sous-titres et le mode de sous-titres choisis d'office.
//! Gardées par le serveur Tentacle (`/api/preferences/…`, `account.serverPreferences`) ; sans
//! serveur, refusé. Chaque geste rend la liste relue.
//!
//! HORS LIGNE (retours du 05/12, demande 3) : la page s'ouvre sur la copie de l'appareil
//! (`store` : photo du serveur, bibliothèques de vidéos) et un geste s'y applique aussitôt — la
//! lecture locale le lit — puis rejoint la file (`queue`), poussée au retour du réseau (`sync`).
//! À l'ouverture d'un titre en ligne, la préférence choisit les pistes (`opening`) ; un titre gardé
//! prend la sienne dans la copie (`pick`). Une piste choisie à la main se retient pour son titre (`item_choice`).

mod choices;
mod item_choice;
mod legacy;
mod local;
mod opening;
pub mod pick;
pub mod queue;
pub mod store;
mod sync;
#[cfg(test)]
mod tests_legacy;
#[cfg(test)]
mod tests_offline;
#[cfg(test)]
mod tests_queue;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::connectivity::offline_now;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::playback::tracks::{LocalTrack, LocalTrackPick};

pub use item_choice::remember_item_tracks;
pub use local::{KeptTitle, local_tracks};
pub use opening::{OpeningTracks, opening_tracks};
pub use sync::{LibraryPrefsSyncReport, sync_library_prefs};

use queue::{TrackValues, effective, photo_of, queue_edit};
use store::AccountCopy;
use sync::{refresh_libraries, send, unreachable};

/// La préférence d'une bibliothèque (`LibraryPreference`). ⚠️ Codes et modes sont rangés chez
/// le serveur : ils ne se renomment pas.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct LibraryPreference {
    pub library_id: String,
    #[serde(default)]
    pub audio_lang: Option<String>,
    #[serde(default)]
    pub subtitle_lang: Option<String>,
    /// `none`, `always`, `forced` ou `signs`.
    #[serde(default = "no_subtitles")]
    pub subtitle_mode: String,
}

fn no_subtitles() -> String {
    "none".to_owned()
}

/// Une bibliothèque de vidéos du compte, telle que la page la nomme (photographiée : hors ligne,
/// la page s'ouvre quand même). ⚠️ Rangée sur l'appareil : les noms ne changent pas.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TrackLibrary {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum LibraryPrefsIntent {
    LibraryPrefs,
    /// Les langues et les modes qu'on propose.
    LibraryPrefChoices,
    LibraryPrefSet {
        library_id: String,
        #[serde(default)]
        audio_lang: Option<String>,
        #[serde(default)]
        subtitle_lang: Option<String>,
        subtitle_mode: String,
    },
    LibraryPrefReset {
        library_id: String,
    },
    /// Au lancement en ligne et à chaque retour du réseau : la file part, les photos se reprennent.
    LibraryPrefsSync,
    /// Les pistes d'un titre GARDÉ (ce que le lecteur liste, les sous-titres gardés à côté par nom
    /// de fichier), d'après la copie de l'appareil — en ligne comme hors ligne.
    LocalTracks {
        item_id: String,
        #[serde(default)]
        series_id: Option<String>,
        #[serde(default)]
        library_id: Option<String>,
        audio: Vec<LocalTrack>,
        subtitles: Vec<LocalTrack>,
        #[serde(default)]
        side_cars: Vec<String>,
    },
}

/// Les préférences de pistes du compte, bibliothèque par bibliothèque.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct LibraryPrefsView {
    pub preferences: Vec<LibraryPreference>,
    /// Les bibliothèques de vidéos du compte (la photo gardée hors ligne) ; vide : inconnues.
    #[serde(default)]
    pub libraries: Vec<TrackLibrary>,
    /// Servi de la copie de l'appareil : le serveur ne répond pas, un geste y est retenu.
    #[serde(default)]
    pub offline: bool,
    /// Les gestes qui attendent le serveur.
    #[serde(default)]
    pub pending: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum LibraryPrefsAnswer {
    LibraryPrefs(LibraryPrefsView),
    LibraryPrefChoices(choices::LibraryPrefChoices),
    /// Un geste rend la liste relue.
    LibraryPrefSet(LibraryPrefsView),
    LibraryPrefReset(LibraryPrefsView),
    LibraryPrefsSync(LibraryPrefsSyncReport),
    LocalTracks(LocalTrackPick),
}

/// La liste du serveur ; une ligne illisible est laissée de côté.
pub fn preferences_of(value: &Value) -> Vec<LibraryPreference> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|row| serde_json::from_value(row.clone()).ok())
        .collect()
}

/// Un identifiant dans un chemin : lettres, chiffres, `-` et `_` passent tels quels.
fn segment(id: &str) -> String {
    id.chars()
        .map(|c| match c {
            'a'..='z' | 'A'..='Z' | '0'..='9' | '-' | '_' => c.to_string(),
            other => format!("%{:02X}", other as u32 & 0xff),
        })
        .collect()
}

fn answer_of(copy: &AccountCopy, offline: bool) -> LibraryPrefsView {
    LibraryPrefsView {
        preferences: effective(&copy.photo, &copy.pending),
        libraries: copy.libraries.clone(),
        offline,
        pending: copy.pending.len() as u32,
    }
}

/// La liste : du serveur (et photographiée), sinon de la copie de l'appareil.
async fn read(context: &CoreContext) -> Result<LibraryPrefsView, Refusal> {
    let tentacle = context.tentacle()?;
    if offline_now(context) {
        return Ok(answer_of(&store::load(context).await?, true));
    }
    // Des gestes faits hors ligne attendent : ils partent avant la relecture.
    if store::load(context).await.is_ok_and(|copy| !copy.pending.is_empty()) {
        let _ = sync::flush(context).await;
    }
    match tentacle.get::<Value>("/api/preferences/").await {
        Ok(rows) => {
            let photo = photo_of(&rows);
            let mut copy = match store::keep_photo(context, photo.clone()).await {
                Ok(copy) => copy,
                Err(_) => AccountCopy {
                    photo,
                    ..AccountCopy::default()
                },
            };
            if let Some(libraries) = refresh_libraries(context).await {
                copy.libraries = libraries;
            }
            Ok(answer_of(&copy, false))
        }
        Err(error) if unreachable(error) => Ok(answer_of(&store::load(context).await?, true)),
        Err(error) => Err(error.into()),
    }
}

/// Retient un geste sur l'appareil (appliqué tout de suite, poussé au retour du réseau).
async fn hold(
    context: &CoreContext,
    library_id: String,
    wanted: Option<TrackValues>,
) -> Result<LibraryPrefsView, Refusal> {
    let now = context.now_ms();
    let copy = store::update(context, |copy| {
        let AccountCopy { pending, photo, .. } = copy;
        queue_edit(pending, photo, &library_id, wanted, now);
    })
    .await?;
    Ok(answer_of(&copy, true))
}

/// Un geste : au serveur s'il répond, sinon retenu.
async fn write(
    context: &CoreContext,
    library_id: String,
    wanted: Option<TrackValues>,
) -> Result<LibraryPrefsView, Refusal> {
    let tentacle = context.tentacle()?;
    if offline_now(context) {
        return hold(context, library_id, wanted).await;
    }
    match send(&tentacle, &library_id, wanted.as_ref()).await {
        Ok(()) => {
            // Le serveur a la dernière valeur : un geste plus ancien de la file n'a plus lieu d'être.
            let _ = store::update(context, |copy| {
                copy.pending.retain(|entry| entry.library_id != library_id)
            })
            .await;
            read(context).await
        }
        Err(error) if unreachable(error) => hold(context, library_id, wanted).await,
        Err(error) => Err(error.into()),
    }
}

pub async fn handle_library_prefs(
    context: &CoreContext,
    intent: LibraryPrefsIntent,
) -> Result<LibraryPrefsAnswer, Refusal> {
    legacy::adopt(context).await;
    match intent {
        LibraryPrefsIntent::LibraryPrefs => read(context).await.map(LibraryPrefsAnswer::LibraryPrefs),
        LibraryPrefsIntent::LibraryPrefChoices => Ok(LibraryPrefsAnswer::LibraryPrefChoices(choices::choices())),
        LibraryPrefsIntent::LibraryPrefSet {
            library_id,
            audio_lang,
            subtitle_lang,
            subtitle_mode,
        } => {
            let values = TrackValues {
                audio_lang: audio_lang.filter(|lang| !lang.is_empty()),
                subtitle_lang: subtitle_lang.filter(|lang| !lang.is_empty()),
                subtitle_mode,
            };
            write(context, library_id, Some(values))
                .await
                .map(LibraryPrefsAnswer::LibraryPrefSet)
        }
        LibraryPrefsIntent::LibraryPrefReset { library_id } => write(context, library_id, None)
            .await
            .map(LibraryPrefsAnswer::LibraryPrefReset),
        LibraryPrefsIntent::LocalTracks {
            item_id,
            series_id,
            library_id,
            audio,
            subtitles,
            side_cars,
        } => {
            let title = KeptTitle {
                item_id: &item_id,
                series_id: series_id.as_deref(),
                library_id: library_id.as_deref(),
            };
            let pick = local_tracks(context, title, &audio, &subtitles, &side_cars).await;
            Ok(LibraryPrefsAnswer::LocalTracks(pick))
        }
        LibraryPrefsIntent::LibraryPrefsSync => {
            context.tentacle()?;
            Ok(LibraryPrefsAnswer::LibraryPrefsSync(sync_library_prefs(context).await?))
        }
    }
}
