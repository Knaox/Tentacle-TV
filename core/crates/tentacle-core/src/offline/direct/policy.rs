//! Les DROITS de garder hors ligne, lus dans la politique Jellyfin du compte.
//!
//! En direct, il n'y a pas de serveur Tentacle pour garder la porte : le cœur
//! applique la MÊME règle que lui (`services/jellyfinPolicy.ts`, backend), à
//! partir de `GET /Users/Me` lu avec le jeton de l'utilisateur. Sémantique
//! vérifiée dans le source de Jellyfin 10.11.11 :
//! - `EnableContentDownloading` garde le vrai `/Items/{id}/Download` (Jellyfin
//!   le revérifie lui-même derrière nous) ;
//! - `EnableMediaConversion` n'est appliqué NULLE PART par Jellyfin : c'est
//!   ici que l'Allégé l'applique, et LUI SEUL — le remux (`pmax`), qui recopie
//!   l'image, ne dépend que des droits de transcodage de lecture ;
//! - bibliothèques : `BlockedMediaFolders` PRIORITAIRE, puis `EnableAllFolders`,
//!   sinon la liste `EnabledFolders`. Comparaison NORMALISÉE (Jellyfin mélange
//!   les formes avec et sans tirets).
//!
//! Lecture impossible → aucun droit (on ferme).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::light::{REMUX_PRESET_ID, TRANSCODE_PRESETS};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct DownloadPolicySnapshot {
    pub enable_content_downloading: bool,
    pub enable_media_conversion: bool,
    pub enable_video_playback_transcoding: bool,
    pub enable_audio_playback_transcoding: bool,
    pub enable_playback_remuxing: bool,
    pub enable_all_folders: bool,
    /// GUID normalisés (minuscules, sans tirets).
    pub enabled_folders: Vec<String>,
    pub blocked_media_folders: Vec<String>,
}

/// Ce que le compte peut garder. ⚠️ Les noms sont ceux de
/// `GET /api/downloads/capabilities` : un client lit la même forme dans les
/// deux modes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct DownloadCapabilities {
    pub downloads: bool,
    /// Le remux — « qualité d'origine en MP4 », palier `pmax`. Il RECOPIE
    /// l'image : seuls les droits de transcodage de lecture l'ouvrent.
    pub remux_downloads: bool,
    pub light_downloads: bool,
    /// Jellyfin peut-il CONVERTIR le son ? `pmax` sort toujours de l'AAC :
    /// sans ce droit, une source sans piste AAC arriverait muette.
    pub audio_conversion: bool,
}

/// `id.replace(/-/g, "").toLowerCase()`.
pub fn normalize_guid(id: &str) -> String {
    id.replace('-', "").to_lowercase()
}

fn flag(policy: &Value, key: &str) -> bool {
    policy.get(key) == Some(&Value::Bool(true))
}

fn guid_list(policy: &Value, key: &str) -> Vec<String> {
    policy
        .get(key)
        .and_then(Value::as_array)
        .map(|list| list.iter().filter_map(Value::as_str).map(normalize_guid).collect())
        .unwrap_or_default()
}

/// La politique d'après la réponse de `GET /Users/Me`. Une réponse sans
/// `Policy` vaut « rien de permis ».
pub fn policy_from_user(user: &Value) -> DownloadPolicySnapshot {
    let empty = Value::Null;
    let policy = user.get("Policy").unwrap_or(&empty);
    DownloadPolicySnapshot {
        enable_content_downloading: flag(policy, "EnableContentDownloading"),
        enable_media_conversion: flag(policy, "EnableMediaConversion"),
        enable_video_playback_transcoding: flag(policy, "EnableVideoPlaybackTranscoding"),
        enable_audio_playback_transcoding: flag(policy, "EnableAudioPlaybackTranscoding"),
        enable_playback_remuxing: flag(policy, "EnablePlaybackRemuxing"),
        enable_all_folders: flag(policy, "EnableAllFolders"),
        enabled_folders: guid_list(policy, "EnabledFolders"),
        blocked_media_folders: guid_list(policy, "BlockedMediaFolders"),
    }
}

pub fn capabilities_from_policy(policy: Option<&DownloadPolicySnapshot>) -> DownloadCapabilities {
    let Some(policy) = policy.filter(|policy| policy.enable_content_downloading) else {
        return DownloadCapabilities::default();
    };
    let can_transcode = policy.enable_video_playback_transcoding || policy.enable_playback_remuxing;
    DownloadCapabilities {
        downloads: true,
        remux_downloads: can_transcode,
        light_downloads: policy.enable_media_conversion && can_transcode,
        audio_conversion: policy.enable_audio_playback_transcoding,
    }
}

/// Ce que ces droits-là donnent droit à demander, dans l'ordre des paliers.
pub fn presets_for(capabilities: &DownloadCapabilities) -> Vec<&'static str> {
    TRANSCODE_PRESETS
        .iter()
        .map(|(id, _)| *id)
        .filter(|id| {
            if *id == REMUX_PRESET_ID {
                capabilities.remux_downloads
            } else {
                capabilities.light_downloads
            }
        })
        .collect()
}

/// La bibliothèque (dossier de collection de premier niveau) d'un titre,
/// d'après `GET /Items/{id}/Ancestors` lu avec le jeton de l'utilisateur — un
/// titre invisible pour lui répond déjà 404. Ordre : parent direct → racine.
/// Le DERNIER `CollectionFolder` est la bibliothèque ; à défaut, le dernier
/// ancêtre.
pub fn library_id_from_ancestors(ancestors: &Value) -> Option<String> {
    let ancestors = ancestors.as_array().filter(|list| !list.is_empty())?;
    let id = |ancestor: &Value| {
        ancestor
            .get("Id")
            .and_then(Value::as_str)
            .filter(|id| !id.is_empty())
            .map(normalize_guid)
    };
    ancestors
        .iter()
        .rev()
        .filter(|ancestor| ancestor.get("Type").and_then(Value::as_str) == Some("CollectionFolder"))
        .find_map(id)
        .or_else(|| ancestors.last().and_then(id))
}

/// Liste noire prioritaire → accès global → liste blanche. `library_id` normalisé.
pub fn is_library_allowed(policy: &DownloadPolicySnapshot, library_id: &str) -> bool {
    if policy.blocked_media_folders.iter().any(|blocked| blocked == library_id) {
        return false;
    }
    policy.enable_all_folders || policy.enabled_folders.iter().any(|enabled| enabled == library_id)
}

/// Ce qu'on veut garder d'un titre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeepKind {
    /// Le fichier tel quel.
    Original,
    /// Un palier qui recompresse (`p1080`, `p720`, `p480`).
    Light,
    /// Le remux (`pmax`) : l'image recopiée, en MP4.
    Remux,
}

/// Le compte peut-il garder CE titre ainsi ? Pendant de `checkDownloadRight`,
/// `checkLightRight` et `checkRemuxRight` : la politique, puis la bibliothèque.
pub fn may_keep(policy: Option<&DownloadPolicySnapshot>, library_id: Option<&str>, kind: KeepKind) -> bool {
    let capabilities = capabilities_from_policy(policy);
    let granted = match kind {
        KeepKind::Original => capabilities.downloads,
        KeepKind::Light => capabilities.light_downloads,
        KeepKind::Remux => capabilities.remux_downloads,
    };
    match (granted, policy, library_id) {
        (true, Some(policy), Some(library_id)) => is_library_allowed(policy, library_id),
        _ => false,
    }
}
