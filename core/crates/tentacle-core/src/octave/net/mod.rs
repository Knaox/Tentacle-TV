//! Le RÉSEAU d'Octave : la bibliothèque musicale, les playlists, les favoris,
//! la source d'un titre et le rapport d'écoute — par le serveur Tentacle
//! (`/api/music/*`, à l'identique des appels d'`api-client` : son contrat est
//! gelé) ou, en direct, par Jellyfin avec le jeton de l'utilisateur.
//!
//! Dans les deux modes la réponse a la forme du contrat de musique
//! (`MusicStatus`, `MusicAlbumPage`, `MusicPlaylistDetail`…) : un client ne
//! sait pas qui l'a rendue.
//!
//! Avec un serveur Tentacle, Jellyfin n'est JAMAIS un repli : un serveur qui
//! ne déclare pas `music.library` n'a pas de musique, et c'est lui qui tient
//! l'« Accès à Octave » de chaque compte.

mod direct;
mod direct_docs;
mod direct_entries;
mod direct_home;
mod direct_lists;
mod direct_media;
mod direct_offline;
mod direct_people;
mod direct_playlists;
mod duplicate;
mod offline_kept;
mod offline_music;
mod report;
mod server;

#[cfg(test)]
mod fake_playlist;
#[cfg(test)]
mod home_tests;
#[cfg(test)]
mod lists_tests;
#[cfg(test)]
mod live_covers;
#[cfg(test)]
mod live_lists;
#[cfg(test)]
mod live_offline;
#[cfg(test)]
mod live_scenario;
#[cfg(test)]
mod live_tests;
#[cfg(test)]
mod offline_plan_tests;
#[cfg(test)]
mod playlist_tests;
#[cfg(test)]
mod server_tests;
#[cfg(test)]
mod tests;

pub use report::report;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::freshness::pages;
use crate::octave::door::offline_removal;
use crate::session::SessionMode;

/// Un appel de musique.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "call", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export, export_to = "octave/")]
pub enum MusicCall {
    /// Y a-t-il une bibliothèque musique pour ce compte, et qui la rend ?
    Status,
    /// Une page d'albums ; `sort` : « name » (défaut), « recent », « year ».
    Albums {
        #[serde(default)]
        cursor: Option<String>,
        #[serde(default)]
        #[ts(type = "number | null")]
        limit: Option<Value>,
        #[serde(default)]
        sort: Option<String>,
    },
    /// Un album et ses titres.
    Album {
        id: String,
    },
    Artists {
        #[serde(default)]
        cursor: Option<String>,
        #[serde(default)]
        #[ts(type = "number | null")]
        limit: Option<Value>,
    },
    /// Un artiste, ses titres phares, ses albums.
    Artist {
        id: String,
    },
    /// L'accueil (serveur seulement pour l'instant).
    Home,
    /// La recherche (serveur seulement pour l'instant).
    Search {
        q: String,
        #[ts(type = "number")]
        limit: Value,
    },
    /// « Titres likés » : les titres favoris du compte.
    Liked {
        #[serde(default)]
        cursor: Option<String>,
        #[serde(default)]
        #[ts(type = "number | null")]
        limit: Option<Value>,
    },
    /// Pose ou retire le favori Jellyfin (le cœur d'un titre).
    SetFavorite {
        id: String,
        favorite: bool,
    },
    Playlists,
    CreatePlaylist {
        name: String,
        item_ids: Vec<String>,
    },
    /// Une playlist et toutes ses entrées, même très nombreuses.
    Playlist {
        id: String,
    },
    UpdatePlaylist {
        id: String,
        #[serde(default)]
        #[ts(optional)]
        name: Option<String>,
        #[serde(default)]
        #[ts(optional)]
        description: Option<String>,
    },
    DeletePlaylist {
        id: String,
    },
    /// Insère à une position (fin si absente). À la position 0 (« un ajout »), le serveur `music.newTracksPlace`
    /// suit le réglage de la playlist ; `place` (« top » | « end ») l'impose (une réinsertion à SA place).
    InsertEntries {
        id: String,
        item_ids: Vec<String>,
        #[serde(default)]
        #[ts(optional)]
        position: Option<f64>,
        #[serde(default)]
        #[ts(optional)]
        place: Option<String>,
    },
    MoveEntry {
        id: String,
        entry_id: String,
        position: f64,
    },
    /// Où entrent les nouveaux titres de la playlist (`music.newTracksPlace`) : « top » | « bottom ».
    SetPlaylistNewTracks {
        id: String,
        place: String,
    },
    RemoveEntry {
        id: String,
        entry_id: String,
    },
    /// L'ordre COMPLET des entrées, après un glisser.
    ReorderPlaylist {
        id: String,
        entry_ids: Vec<String>,
    },
    /// La source de lecture d'un titre de la bibliothèque.
    Source {
        id: String,
    },
    /// Le rapport d'écoute (« start », « progress », « pause », « stop »).
    Playback {
        item_id: String,
        position_ms: f64,
        event: String,
        #[serde(default)]
        #[ts(optional)]
        completed: Option<bool>,
    },
    /// La préférence d'ordre d'une liste (« liked », `playlist:<id>`).
    ListPrefs {
        key: String,
    },
    /// Remplace la préférence d'ordre d'une liste ; rend ce qui est gardé.
    SaveListPrefs {
        key: String,
        #[ts(as = "crate::octave::lists::list_order::MusicListPrefs")]
        prefs: Value,
    },
    /// Les favoris de la bibliothèque, par rubrique, et l'ordre de chacune.
    Shelves,
    /// Pose ou retire un favori de la bibliothèque (`MusicShelfFavoriteRequest`).
    ShelfFavorite {
        #[ts(type = "Record<string, unknown>")]
        request: Value,
    },
    /// L'ordre personnel d'une rubrique (« albums », « artists », « playlists »).
    ShelfOrder {
        section: String,
        keys: Vec<String>,
    },
    /// D'où et sous quelle forme garder hors ligne des titres de la bibliothèque (200 au plus).
    OfflinePlan {
        ids: Vec<String>,
    },
    /// Dupliquer une playlist : une playlist NEUVE du compte, les titres de la bibliothèque dans le
    /// même ordre (création, puis ajouts par lots) → son détail. Composé par le cœur (`duplicate.rs`).
    DuplicatePlaylist {
        id: String,
        name: String,
    },
    /// Le lien de partage d'une playlist (`MUSIC_SHARE_ROUTES.owner`) : le lire, le créer (ou le rendre),
    /// le révoquer (`op` : « get », « create », « revoke ») — serveur seulement (`music.playlistShare`).
    PlaylistShare {
        id: String,
        op: String,
    },
    /// Les membres d'une playlist partagée (`music.playlistMembers`) : `MusicPlaylistSharing`.
    PlaylistMembers {
        id: String,
    },
    /// Ajoute un membre ou change son droit (« read », « add », « remove ») — le propriétaire.
    SetPlaylistMember {
        id: String,
        user_id: String,
        right: String,
    },
    /// Retire un membre — le propriétaire.
    RemovePlaylistMember {
        id: String,
        user_id: String,
    },
    /// QUITTER une playlist partagée — un membre, pour lui-même.
    LeavePlaylist {
        id: String,
    },
    /// Les comptes à qui partager (ni soi, ni invité, ni compte désactivé).
    PlaylistMemberCandidates,
    /// La suite d'une file (`music.suggestions`, `MusicSuggestionsRequest`) — serveur seulement (M-17).
    Suggestions {
        #[ts(type = "unknown")]
        body: Value,
    },
    /// Enrichir une playlist (`music.enrich`, M-18) — serveur seulement. `op` : « get », « set » (`enabled`),
    /// « refresh », « remove » et « block » (`suggestion_id`) ; la réponse est toujours `MusicEnrichState`.
    Enrich {
        id: String,
        op: String,
        #[serde(default)]
        #[ts(optional)]
        enabled: Option<bool>,
        #[serde(default)]
        #[ts(optional)]
        suggestion_id: Option<String>,
    },
    /// Des titres de la bibliothèque par MBID d'enregistrement (`MusicByMbidResponse`) — serveur seulement.
    ByMbid {
        recordings: Vec<String>,
    },
    /// Ce que la bibliothèque a parmi des titres et albums d'ailleurs (`music.libraryMatch`, `MusicMatchRequest` →
    /// `MusicMatchResponse`) — serveur seulement. Les listes de l'extension l'appliquent d'elles-mêmes (`octave/rows`).
    Match {
        #[ts(type = "unknown")]
        request: Value,
    },
    /// L'historique de recherche du COMPTE (`music.searchHistory`, `MusicSearchHistory`) — serveur seulement.
    SearchHistory,
    /// Des entrées à y ajouter (le corps de `POST /search-history` : `{ queries?, tracks? }`) ; rend l'historique.
    SearchHistoryAdd {
        #[ts(type = "unknown")]
        body: Value,
    },
    /// Une entrée à en effacer, ou tout (`{ kind: "query", text }`, `{ kind: "track", key }`, `{ kind: "all" }`).
    SearchHistoryForget {
        #[ts(type = "unknown")]
        body: Value,
    },
}

/// Qui rend la musique de cette session.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveMusicProvider")]
pub enum MusicProvider {
    Jellyfin,
    Tentacle,
}

/// Qui rend la musique : Jellyfin en direct ; avec un serveur Tentacle, lui
/// seul, s'il déclare `music.library`. `Err` : personne (pas de session, ou
/// un serveur qui n'a pas de musique).
pub fn music_provider(context: &CoreContext) -> Result<MusicProvider, Refusal> {
    match context.session.mode() {
        None => Err(Refusal("no_session")),
        Some(SessionMode::Direct) => Ok(MusicProvider::Jellyfin),
        Some(SessionMode::Server) if context.capabilities.server_has("music.library") => Ok(MusicProvider::Tentacle),
        Some(SessionMode::Server) => Err(Refusal("octave_not_available")),
    }
}

/// Un appel simple, chez son fournisseur.
async fn dispatch(context: &CoreContext, provider: MusicProvider, call: MusicCall) -> Result<Value, Refusal> {
    match provider {
        MusicProvider::Tentacle => server::run(context, call).await,
        MusicProvider::Jellyfin => direct::run(context, call).await,
    }
}

/// Le plus long qu'une demande de musique attend la configuration du serveur (lancement).
const CAPABILITIES_WAIT_MS: u64 = 10_000;
const CAPABILITIES_POLL_MS: u64 = 50;

thread_local! {
    /// Une relecture de la configuration est en cours (une seule pour toutes les demandes).
    static REREADING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Le plus long qu'une demande attend que la séance soit relue.
const SESSION_WAIT_MS: u64 = 3_000;

/// Un lien qui ouvre l'app fermée (un titre partagé depuis Shazam) demande sa page avant que la séance ait été relue : la
/// demande l'attend, au lieu de rendre « pas de séance ». Personne n'est connecté : elle le dit au bout de ce temps.
async fn session_ready(context: &CoreContext) {
    let mut waited = 0;
    while context.session.mode().is_none() && waited < SESSION_WAIT_MS {
        context.timers.wait(CAPABILITIES_POLL_MS).await;
        waited += CAPABILITIES_POLL_MS;
    }
}

/// Avec un serveur, la musique se décide sur SES capacités (`music.library`). Tant que sa configuration
/// n'a pas répondu — le lancement —, une demande l'ATTEND (10 s au plus) au lieu de rendre « pas de
/// musique » : l'accueil d'Octave ouvert au lancement disait « impossible de charger » (D-48, vague 4E).
/// Une configuration qui a ÉCHOUÉ (réseau, 429) est relue, une fois pour toutes les demandes du moment :
/// sans cela Octave restait sans musique jusqu'au prochain changement de séance.
pub(crate) async fn capabilities_ready(context: &CoreContext) {
    session_ready(context).await;
    if context.session.mode() != Some(SessionMode::Server) {
        return;
    }
    let capabilities = &context.capabilities;
    let mut waited = 0;
    let busy = || !capabilities.settled() || REREADING.get();
    if !busy() && !capabilities.known() {
        REREADING.set(true);
        let _ = crate::capabilities::handle(context, crate::capabilities::CapabilitiesIntent::Refresh).await;
        REREADING.set(false);
    }
    while busy() && waited < CAPABILITIES_WAIT_MS {
        context.timers.wait(CAPABILITIES_POLL_MS).await;
        waited += CAPABILITIES_POLL_MS;
    }
}

/// Un appel de musique, rendu par qui de droit.
pub async fn run(context: &CoreContext, call: MusicCall) -> Result<Value, Refusal> {
    // Hors ligne : la musique GARDÉE répond, rien ne part (`offline_music.rs`, vague 4J). Le tri d'une liste, lui, se
    // retrouve parmi les pages gardées d'un téléphone : une vue composée ici le demande par ce chemin.
    if crate::connectivity::offline_now(context) {
        if let Some(prefs) = pages::of_call(context, "music", &call) {
            return Ok(prefs);
        }
        return offline_music::run(context, call).await;
    }
    let prefs = matches!(call, MusicCall::ListPrefs { .. }).then(|| call.clone());
    capabilities_ready(context).await;
    let provider = match (music_provider(context), &call) {
        (Ok(provider), _) => provider,
        // « Y a-t-il de la musique ? » se répond toujours : non, sans erreur.
        (Err(Refusal("octave_not_available")), MusicCall::Status) => {
            return Ok(
                json!({ "available": false, "libraryId": null, "indexReady": false, "trackCount": 0, "provider": null }),
            );
        }
        (Err(refusal), _) => return Err(refusal),
    };
    let is_status = matches!(call, MusicCall::Status);
    if let MusicCall::DuplicatePlaylist { id, name } = call {
        return duplicate::duplicate_playlist(context, provider, &id, &name).await;
    }
    // Un titre qui part d'une playlist : sa copie gardée attend que l'avis « Annuler » soit passé.
    let leaves = match &call {
        MusicCall::RemoveEntry { id, .. } => Some(id.clone()),
        _ => None,
    };
    if let Some(playlist) = &leaves {
        offline_removal::hold(context, playlist);
    }
    let answer = dispatch(context, provider, call).await;
    if let Some(playlist) = &leaves {
        offline_removal::settle(context, playlist);
    }
    let mut answer = answer?;
    // Seulement pour qui a déjà des pages gardées : le bureau n'en a pas ici.
    if let Some(call) = prefs.filter(|_| pages::any(context)) {
        pages::keep_call(context, "music", &call, &answer);
    }
    // L'état dit AUSSI qui rend la musique : la porte d'Octave dans les deux modes.
    if is_status && let Some(fields) = answer.as_object_mut() {
        fields.insert("provider".to_owned(), json!(provider));
    }
    Ok(answer)
}
