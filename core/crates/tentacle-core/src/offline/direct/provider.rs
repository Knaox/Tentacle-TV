//! Jellyfin EN DIRECT comme fournisseur du hors ligne : ce que la politique
//! de transfert reçoit quand il n'y a pas de serveur Tentacle.
//!
//! - L'ORIGINAL : `GET /Items/{id}/Download`, que Jellyfin sert par plage
//!   d'octets (la reprise tient) et garde lui-même (`EnableContentDownloading`).
//! - L'ALLÉGÉ : `GET /Videos/{id}/main.m3u8`, puis ses segments un à un.
//!
//! Le jeton de l'UTILISATEUR voyage dans l'en-tête `Authorization` que la
//! session a fabriqué (identité de l'appareil comprise) — jamais dans l'URL,
//! jamais une clé d'administration.

use super::light::{LightRequest, LightSession, light_hls_params};
use super::query::{encode_uri_component, form_query};
use crate::offline::engine::rows::OfflineVariant;
use crate::offline::engine::transfer::{HostCall, StopTranscode, TranscodeSession, TransferJob};

/// Ce qu'il faut pour parler à Jellyfin au nom de l'utilisateur.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DirectCreds {
    /// L'adresse de Jellyfin, sans barre finale.
    pub base_url: String,
    /// La valeur de l'en-tête `Authorization` (`MediaBrowser … Token="…"`).
    pub authorization: String,
}

impl DirectCreds {
    pub fn headers(&self) -> Vec<(String, String)> {
        vec![("Authorization".to_owned(), self.authorization.clone())]
    }

    fn stop(&self) -> StopTranscode {
        StopTranscode {
            base_url: format!("{}/Videos/ActiveEncodings", self.base_url),
            headers: self.headers(),
        }
    }

    /// L'arrêt du transcodage d'une session — à toute sortie d'un allégé.
    pub fn stop_call(&self, session: &LightSession) -> HostCall {
        self.stop().call(&TranscodeSession {
            play_session_id: session.play_session_id.clone(),
            device_id: session.device_id.clone(),
        })
    }
}

/// Le travail de l'Original : repris par plage, contrôlé à l'octet près.
pub fn original_job(creds: &DirectCreds, item_id: &str, final_path: &str, expected_size: Option<i64>) -> TransferJob {
    TransferJob {
        url: format!("{}/Items/{}/Download", creds.base_url, encode_uri_component(item_id)),
        headers: creds.headers(),
        final_path: final_path.to_owned(),
        variant: OfflineVariant::Original,
        expected_size,
        transcode_session: None,
        stop: creds.stop(),
        resumable: None,
        release: None,
        // Jellyfin refuse lui-même un compte sans le droit : ce n'est pas une
        // coupure à relancer sans fin.
        forbidden_is_unavailable: true,
    }
}

/// L'adresse de la liste des segments d'un allégé.
pub fn playlist_url(creds: &DirectCreds, request: &LightRequest, session: &LightSession) -> String {
    format!(
        "{}/Videos/{}/main.m3u8?{}",
        creds.base_url,
        encode_uri_component(&request.item_id),
        form_query(&light_hls_params(request, session))
    )
}

/// Le travail d'UNE pièce d'un allégé. Elle repart toujours de zéro (elle
/// est petite), sans contrôle de taille. Aucune session ici : le transcodage
/// ne s'arrête PAS entre deux segments — seulement à la sortie du fichier.
pub fn piece_job(creds: &DirectCreds, url: &str, piece_path: &str) -> TransferJob {
    TransferJob {
        url: url.to_owned(),
        headers: creds.headers(),
        final_path: piece_path.to_owned(),
        variant: OfflineVariant::Light,
        expected_size: None,
        transcode_session: None,
        stop: creds.stop(),
        resumable: Some(false),
        release: None,
        forbidden_is_unavailable: true,
    }
}
