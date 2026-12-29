//! LA SYNCHRONISATION des langues par bibliothèque, au retour du réseau (retours du 05/12) : les
//! gestes faits sans serveur partent — chacun tranché contre la ligne du serveur (`queue::settle`)
//! —, puis l'appareil reprend ses photos (préférences, bibliothèques de vidéos, langues retenues
//! par contenu) pour la prochaine fois qu'il sera seul. Le shell la demande au lancement en ligne
//! et à chaque retour du réseau (`offline_resync.rs`) ; la page des réglages, en ligne, avant de
//! relire la liste.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use super::pick::ItemTrackPref;
use super::queue::{PendingPref, Settle, TrackValues, photo_of, settle};
use super::store::{self, ITEM_PREFS_MAX};
use super::{TrackLibrary, segment};
use crate::connectivity::offline_now;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::HttpMethod;
use crate::library::remote::fetch::Remote;
use crate::library::remote::libraries::library_views;
use crate::session::{TentacleClient, TentacleError};

/// Ce qu'une synchronisation a fait des gestes en attente.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct LibraryPrefsSyncReport {
    /// Envoyés au serveur.
    pub pushed: u32,
    /// Le serveur avait déjà cette valeur.
    pub already_there: u32,
    /// Changés ailleurs, plus récemment : la valeur du serveur reste.
    pub kept_server: u32,
    /// Refusés tels quels par le serveur (abandonnés).
    pub refused: u32,
    /// Encore en attente (le serveur a cessé de répondre en route).
    pub remaining: u32,
}

/// Le serveur ne répond pas (hors ligne, coupure, redémarrage) : un geste se retient.
pub(super) fn unreachable(error: TentacleError) -> bool {
    matches!(error, TentacleError::Transport(_) | TentacleError::Unavailable(_))
}

/// Envoie UN geste : `PUT /api/preferences` (la bibliothèque dans le corps) ou le retrait.
pub(super) async fn send(
    tentacle: &TentacleClient,
    library_id: &str,
    wanted: Option<&TrackValues>,
) -> Result<(), TentacleError> {
    match wanted {
        Some(values) => {
            let body = json!({
                "libraryId": library_id,
                "audioLang": values.audio_lang,
                "subtitleLang": values.subtitle_lang,
                "subtitleMode": values.subtitle_mode,
            });
            tentacle.write(HttpMethod::Put, "/api/preferences", Some(&body)).await
        }
        None => {
            let path = format!("/api/preferences/{}", segment(library_id));
            match tentacle.write(HttpMethod::Delete, &path, None::<&Value>).await {
                // 404 : déjà absente chez le serveur — c'est ce qu'on voulait.
                Err(TentacleError::NotFound) => Ok(()),
                other => other,
            }
        }
    }
}

/// Vide la file : chaque geste tranché contre le serveur, envoyé s'il gagne.
pub async fn flush(context: &CoreContext) -> Result<LibraryPrefsSyncReport, Refusal> {
    let pending = store::load(context).await?.pending;
    let mut report = LibraryPrefsSyncReport::default();
    if pending.is_empty() {
        return Ok(report);
    }
    if offline_now(context) {
        report.remaining = pending.len() as u32;
        return Ok(report);
    }
    let tentacle = context.tentacle()?;
    let photo = photo_of(&tentacle.get::<Value>("/api/preferences/").await?);
    let mut handled: Vec<&PendingPref> = Vec::new();
    for entry in &pending {
        let server = photo.iter().find(|row| row.library_id == entry.library_id);
        match settle(entry, server) {
            Settle::AlreadyThere => report.already_there += 1,
            Settle::ServerWins => report.kept_server += 1,
            Settle::Push => match send(&tentacle, &entry.library_id, entry.wanted.as_ref()).await {
                Ok(()) => report.pushed += 1,
                Err(error) if unreachable(error) => break,
                Err(_) => report.refused += 1,
            },
        }
        handled.push(entry);
    }
    // Retirées seulement si elles n'ont pas changé pendant l'envoi (un geste plus récent reste).
    let copy = store::update(context, |copy| {
        copy.pending.retain(|entry| !handled.contains(&entry));
    })
    .await?;
    report.remaining = copy.pending.len() as u32;
    if let Ok(rows) = tentacle.get::<Value>("/api/preferences/").await {
        let _ = store::keep_photo(context, photo_of(&rows)).await;
    }
    Ok(report)
}

/// Les bibliothèques de vidéos du compte (D-15 : ni musique ni playlists), photographiées.
pub(super) async fn refresh_libraries(context: &CoreContext) -> Option<Vec<TrackLibrary>> {
    let remote = Remote::open(context).ok()?;
    let views = library_views(&remote).await.ok()?;
    let libraries: Vec<TrackLibrary> = views
        .into_iter()
        .filter(|entry| !matches!(entry.view.collection_type.as_deref(), Some("music" | "playlists")))
        .map(|entry| TrackLibrary {
            id: entry.view.id,
            name: entry.view.name,
        })
        .collect();
    let kept = libraries.clone();
    store::update(context, move |copy| copy.libraries = kept).await.ok()?;
    Some(libraries)
}

/// Les langues retenues par contenu (`GET /api/preferences/items`, les plus récentes d'abord).
async fn refresh_items(context: &CoreContext) -> Option<()> {
    let rows: Value = context.tentacle().ok()?.get("/api/preferences/items").await.ok()?;
    let items: Vec<ItemTrackPref> = rows
        .as_array()?
        .iter()
        .filter_map(|row| serde_json::from_value(row.clone()).ok())
        .take(ITEM_PREFS_MAX)
        .collect();
    store::update(context, move |copy| copy.items = items).await.ok()?;
    Some(())
}

/// La synchronisation complète : la file, puis les photos. Hors ligne : rien ne part.
pub async fn sync_library_prefs(context: &CoreContext) -> Result<LibraryPrefsSyncReport, Refusal> {
    // Au lancement, le moteur mène ce tour de lui-même (`offline/runtime/returns.rs`) : ce que l'app d'avant avait en file en est.
    super::legacy::adopt(context).await;
    let report = flush(context).await?;
    if !offline_now(context) {
        if let Ok(rows) = context.tentacle()?.get::<Value>("/api/preferences/").await {
            let _ = store::keep_photo(context, photo_of(&rows)).await;
        }
        let _ = refresh_libraries(context).await;
        let _ = refresh_items(context).await;
    }
    Ok(report)
}
