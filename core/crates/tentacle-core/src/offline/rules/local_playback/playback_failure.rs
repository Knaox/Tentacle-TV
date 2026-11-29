//! Classement d'un échec de lecture LOCALE : erreur de MÉDIA ou erreur de LECTEUR.
//!
//! Portage à l'identique de `playback/playbackFailure.ts` (offline-core). Le
//! seul discriminant fiable est la VÉRIFICATION D'EXISTENCE du fichier après
//! l'échec — un code d'erreur du lecteur natif sort autant pour un fichier
//! disparu que pour un décodeur absent. D'où la règle, volontairement
//! étroite : « média » seulement en lecture locale ET sur une sonde formelle
//! « le fichier n'est plus là » ; « lecteur » pour tout le reste, sonde muette
//! comprise. Dans le doute, le repli du lecteur reste le comportement sûr.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum OfflinePlaybackFailureKind {
    Media,
    Player,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflinePlaybackFailure {
    pub kind: OfflinePlaybackFailureKind,
    /// Clé i18n complète (« player:… ») quand le message est des nôtres.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub message_key: Option<String>,
    /// Détail brut du lecteur — injecté dans un message générique en dernier recours.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub detail: Option<String>,
    /// L'échec est survenu EN PLEINE lecture (la première image était passée).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub started: Option<bool>,
}

/// `local_file_present` : le verdict de la sonde d'existence ; `None` = sonde
/// impossible — jamais « média » sans preuve.
pub fn classify_local_playback_failure(
    is_local_playback: bool,
    local_file_present: Option<bool>,
    detail: Option<&str>,
) -> OfflinePlaybackFailure {
    let failure = |kind, detail: Option<&str>| OfflinePlaybackFailure {
        kind,
        message_key: None,
        detail: detail.map(str::to_owned),
        started: None,
    };
    if is_local_playback && local_file_present == Some(false) {
        return failure(OfflinePlaybackFailureKind::Media, None);
    }
    failure(OfflinePlaybackFailureKind::Player, detail)
}
