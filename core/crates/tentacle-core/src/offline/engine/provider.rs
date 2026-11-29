//! Le serveur TENTACLE comme fournisseur du hors ligne : les adresses d'où
//! tirer le média, à l'identique de `core/worker.ts` (offline-core).
//!
//! ⚠️ Ces adresses sont le contrat réseau du serveur (GELÉ) : routes,
//! paramètres et leur ordre ne changent pas.

use super::rows::{OfflineFile, OfflineVariant};
use super::transfer::{HostCall, StopTranscode, TransferJob};
use crate::offline::direct::query::encode_uri_component;

/// Les identifiants de connexion : EN MÉMOIRE seulement, jamais en base.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServerCreds {
    pub server_url: String,
    pub token: String,
}

/// La préparation tenue par le serveur (`offline.serverPrepare`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServerPrepare {
    /// L'étiquette de CET appareil : seule une préparation qu'il a déjà lue
    /// lui est reprise par plage.
    pub tag: String,
}

/// Les paramètres d'un fichier Allégé : palier et pistes.
fn light_query(file: &OfflineFile) -> String {
    let mut query = format!(
        "?mediaSourceId={}&preset={}",
        file.media_source_id,
        file.preset.as_deref().unwrap_or("p720")
    );
    if let Some(index) = file.audio_stream_index {
        query.push_str(&format!("&audioStreamIndex={index}"));
    }
    if let Some(index) = file.burn_subtitle_index {
        query.push_str(&format!("&burnSubtitleIndex={index}"));
    }
    query
}

/// L'adresse du média, selon la variante. Un Allégé passe par la préparation
/// du serveur quand il la sait faire (`prepared`), sinon par le transcodage
/// tiré en direct (`light`).
pub fn media_url(server_url: &str, file: &OfflineFile, prepare: Option<&ServerPrepare>) -> String {
    // Un titre de musique dit lui-même d'où le tirer.
    if let Some(source_path) = &file.source_path {
        return format!("{server_url}{source_path}");
    }
    if file.variant == OfflineVariant::Original {
        return format!(
            "{server_url}/api/downloads/original/{}?mediaSourceId={}",
            file.item_id, file.media_source_id
        );
    }
    match prepare {
        Some(prepare) => format!(
            "{server_url}/api/downloads/prepared/{}{}&tag={}",
            file.item_id,
            light_query(file),
            encode_uri_component(&prepare.tag)
        ),
        None => format!("{server_url}/api/downloads/light/{}{}", file.item_id, light_query(file)),
    }
}

/// Ce que le serveur efface quand le fichier est chez nous : la préparation
/// de CE fichier.
pub fn prepared_release_url(server_url: &str, file: &OfflineFile) -> String {
    format!(
        "{server_url}/api/downloads/prepared/{}{}",
        file.item_id,
        light_query(file)
    )
}

/// Le travail d'un fichier tiré du serveur Tentacle.
pub fn server_job(
    creds: &ServerCreds,
    file: &OfflineFile,
    final_path: &str,
    server_prepare: Option<&ServerPrepare>,
) -> TransferJob {
    // La préparation ne vaut ni pour l'Original ni pour un titre de musique.
    let prepare = server_prepare.filter(|_| file.variant != OfflineVariant::Original && file.source_path.is_none());
    let bearer = vec![("Authorization".to_owned(), format!("Bearer {}", creds.token))];
    TransferJob {
        url: media_url(&creds.server_url, file, prepare),
        headers: bearer.clone(),
        final_path: final_path.to_owned(),
        variant: file.variant,
        expected_size: file.expected_size,
        // Le bureau lit la session dans les en-têtes de réponse ; la
        // préparation du serveur n'en a pas : elle est à lui.
        transcode_session: None,
        stop: StopTranscode {
            base_url: format!("{}/api/jellyfin/Videos/ActiveEncodings", creds.server_url),
            headers: vec![("X-Emby-Token".to_owned(), creds.token.clone())],
        },
        resumable: Some(file.variant == OfflineVariant::Original || prepare.is_some()),
        release: prepare.map(|_| HostCall {
            url: prepared_release_url(&creds.server_url, file),
            headers: bearer,
        }),
        // Le serveur répond 404 à un compte sans le droit ; un 403 de sa part
        // est un jeton à rafraîchir (une pause système repart d'elle-même).
        forbidden_is_unavailable: false,
    }
}
