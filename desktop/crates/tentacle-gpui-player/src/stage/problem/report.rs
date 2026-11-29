//! Un échec du lecteur DIT dans la forme commune (`PlaybackFailure` du moteur) : ce que
//! `desktopPlaybackReport` (`apps/web/src/hooks/playbackFailure.ts`) fait d'une fin de fichier de
//! mpv, et ce que la page de lecture de CEF fait d'une fiche ou d'une négociation en échec
//! (`useWebPlaybackProblem` : la requête, sa cible, son statut). La sonde du flux dira ensuite si
//! c'est le réseau, le serveur, le fichier ou le lecteur.

use serde_json::{Value, json};
use tentacle_client::PlaybackOpenFailure;
use tentacle_core::playback::recovery::{
    PlaybackEngineFailure, PlaybackFailure, PlaybackFailureKind, PlaybackFailureMarker, PlaybackFailureTarget,
};

use crate::contract::{PlayerError, PlayerErrorCode};
use crate::session::Opening;

/// Les `mpv_error` qui accusent le lecteur LUI-MÊME (`MPV_ENGINE_ERRORS`) : mémoire, cœur non
/// initialisé, sorties audio et vidéo impossibles, erreur générique.
const MPV_ENGINE_ERRORS: [i64; 5] = [-2, -3, -14, -15, -20];

/// `mpv_error_string` des codes d'une fin de fichier en erreur (`MPV_ERROR_STRINGS`).
fn mpv_error_string(code: i64) -> Option<&'static str> {
    match code {
        -13 => Some("loading failed"),
        -16 => Some("nothing to play"),
        -17 => Some("unrecognized file format"),
        -18 => Some("unsupported"),
        _ => None,
    }
}

/// `desktopPlaybackReport` : l'échec du lecteur de bureau. Un cœur qui ne naît pas, ou un code qui
/// accuse mpv, n'attend aucune sonde (`engineFailed`) ; le reste est un message de mpv (`mpvFailure` :
/// « nothing to play », « unrecognized file format », « unsupported » disent un format ; « loading
/// failed » ne dit pas pourquoi). `None` : rien à dire (une ouverture remplacée).
pub(super) fn player_failure(error: PlayerError) -> Option<PlaybackFailure> {
    let marker = |marker| PlaybackFailure::Marker {
        marker,
        jellyfin_error_code: None,
    };
    match (error.code, error.engine_code) {
        (PlayerErrorCode::Aborted | PlayerErrorCode::MediaMissing, _) => None,
        // Le cœur ou sa surface n'ont pas pu naître (`mpv-init` de CEF) : le lecteur, par nature.
        (PlayerErrorCode::EngineFailed, _) => Some(marker(PlaybackFailureMarker::EngineFailed)),
        (_, Some(code)) if MPV_ENGINE_ERRORS.contains(&code) => Some(marker(PlaybackFailureMarker::EngineFailed)),
        (_, code) => {
            let message = match code {
                Some(code) => mpv_error_string(code).map_or_else(|| format!("mpv error {code}"), str::to_owned),
                None => String::new(),
            };
            // `MPV_DECODE` de `mpvFailure` : un format que mpv ne lit pas.
            let decode = matches!(code, Some(-18..=-16));
            Some(PlaybackFailure::Engine {
                failure: PlaybackEngineFailure {
                    status: None,
                    kind: decode.then_some(PlaybackFailureKind::Decode),
                    engine: "mpv".to_owned(),
                    code: code.map(|code| code.to_string()),
                    message: Some(message),
                },
            })
        }
    }
}

/// L'erreur d'une requête telle que la page la sérialise : son statut, sinon l'échec de `fetch`
/// (le moteur dit « injoignable » là où le navigateur rend `TypeError: Failed to fetch`).
fn request_error(status: Option<u16>) -> Value {
    match status {
        Some(status) => json!({ "status": status, "message": format!("HTTP {status}") }),
        None => json!({ "message": "Failed to fetch", "name": "TypeError" }),
    }
}

/// Le refus du moteur pour la fiche (`load_watch_item` : `not_found`, `forbidden`, le reste
/// injoignable) mis en statut, comme la réponse que la page aurait reçue.
fn refusal_status(code: &str) -> Option<u16> {
    match code {
        "not_found" | "invalid_item_id" => Some(404),
        "forbidden" => Some(403),
        "no_session" => Some(401),
        _ => None,
    }
}

/// La fiche n'a pas pu se lire, ou la négociation a échoué : sans elles, rien ne se lit.
pub(super) fn opening_failure(
    item_id: &str,
    watch_refusal: Option<&str>,
    opening: &Opening,
) -> Option<PlaybackFailure> {
    if let Some(code) = watch_refusal {
        return Some(PlaybackFailure::Request {
            error: request_error(refusal_status(code)),
            target: PlaybackFailureTarget::Relayed,
            request: Some(format!("GET /Items/{item_id}")),
        });
    }
    let negotiation = Some(format!("POST /Items/{item_id}/PlaybackInfo"));
    match opening {
        Opening::Refused(PlaybackOpenFailure::Refusal { refusal }) => {
            Some(PlaybackFailure::Refusal { refusal: *refusal })
        }
        Opening::Refused(PlaybackOpenFailure::NoMediaSource { jellyfin_error_code }) => Some(PlaybackFailure::Marker {
            marker: PlaybackFailureMarker::NoMediaSource,
            jellyfin_error_code: jellyfin_error_code.clone(),
        }),
        Opening::Refused(PlaybackOpenFailure::Request { status }) => Some(PlaybackFailure::Request {
            error: request_error(*status),
            target: PlaybackFailureTarget::Relayed,
            request: negotiation,
        }),
        Opening::Failed(code) => Some(PlaybackFailure::Request {
            error: request_error(refusal_status(code)),
            target: PlaybackFailureTarget::Relayed,
            request: negotiation,
        }),
        Opening::Pending | Opening::Ready => None,
    }
}
