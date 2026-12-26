//! UN ÉCHEC DIT DANS LA FORME COMMUNE (`PlaybackFailure`) : la fin de fichier de mpv, l'erreur du lecteur du système, la
//! fiche ou la négociation refusées. La sonde du flux dira ensuite si c'est le réseau, le serveur, le fichier ou le
//! lecteur.

use serde_json::{Value, json};

use super::report::PlayerFault;
use super::state::{Refused, Session};
use crate::playback::open::PlaybackOpenFailure;
use crate::playback::recovery::{
    PlaybackEngineFailure, PlaybackFailure, PlaybackFailureKind, PlaybackFailureMarker, PlaybackFailureTarget,
    mpv_failure, system_player_failure,
};

/// Les `mpv_error` qui accusent le lecteur LUI-MÊME : mémoire, cœur non initialisé, sorties audio et vidéo impossibles,
/// erreur générique.
const MPV_ENGINE_ERRORS: [i64; 5] = [-2, -3, -14, -15, -20];

/// `mpv_error_string` des codes d'une fin de fichier en erreur.
fn mpv_error_string(code: i64) -> Option<&'static str> {
    match code {
        -13 => Some("loading failed"),
        -16 => Some("nothing to play"),
        -17 => Some("unrecognized file format"),
        -18 => Some("unsupported"),
        _ => None,
    }
}

fn marker(marker: PlaybackFailureMarker) -> PlaybackFailure {
    PlaybackFailure::Marker {
        marker,
        jellyfin_error_code: None,
    }
}

/// Le code d'une fin de fichier de mpv. « loading failed » ne dit pas pourquoi ; les trois autres disent un format.
fn mpv_code(code: Option<i64>) -> PlaybackFailure {
    if code.is_some_and(|code| MPV_ENGINE_ERRORS.contains(&code)) {
        return marker(PlaybackFailureMarker::EngineFailed);
    }
    let message = match code {
        Some(code) => mpv_error_string(code).map_or_else(|| format!("mpv error {code}"), str::to_owned),
        None => String::new(),
    };
    let decode = matches!(code, Some(-18..=-16));
    PlaybackFailure::Engine {
        failure: PlaybackEngineFailure {
            status: None,
            kind: decode.then_some(PlaybackFailureKind::Decode),
            engine: "mpv".to_owned(),
            code: code.map(|code| code.to_string()),
            message: Some(message),
        },
    }
}

/// L'échec du lecteur ; `None` : rien à dire (une ouverture remplacée, un fichier disparu qui a son écran).
pub(super) fn player_failure(fault: &PlayerFault) -> Option<PlaybackFailure> {
    Some(match fault {
        PlayerFault::Replaced | PlayerFault::MissingFile => return None,
        PlayerFault::EngineFailed => marker(PlaybackFailureMarker::EngineFailed),
        PlayerFault::StreamLost => mpv_code(None),
        PlayerFault::Mpv {
            code: None,
            message: Some(message),
        } => PlaybackFailure::Engine {
            failure: mpv_failure(message),
        },
        PlayerFault::Mpv { code, .. } => mpv_code(*code),
        PlayerFault::System { error } => PlaybackFailure::Engine {
            failure: system_player_failure(error),
        },
    })
}

/// L'erreur d'une requête : son statut, sinon l'échec du réseau tel qu'un navigateur le dit.
fn request_error(status: Option<u16>) -> Value {
    match status {
        Some(status) => json!({ "status": status, "message": format!("HTTP {status}") }),
        None => json!({ "message": "Failed to fetch", "name": "TypeError" }),
    }
}

/// Un refus du moteur mis en statut, comme la réponse qu'on aurait reçue.
fn refusal_status(code: &str) -> Option<u16> {
    match code {
        "not_found" | "invalid_item_id" => Some(404),
        "forbidden" => Some(403),
        "no_session" => Some(401),
        _ => None,
    }
}

fn request(status: Option<u16>, request: String) -> PlaybackFailure {
    PlaybackFailure::Request {
        error: request_error(status),
        target: PlaybackFailureTarget::Relayed,
        request: Some(request),
    }
}

/// Le titre n'a pas pu se lire, ou la négociation a échoué : sans eux, rien ne se lit.
pub(super) fn opening_failure(session: &Session) -> Option<PlaybackFailure> {
    let item_id = &session.target.item_id;
    if let Some(Err(code)) = &session.item {
        return Some(request(refusal_status(code), format!("GET /Items/{item_id}")));
    }
    let negotiation = || format!("POST /Items/{item_id}/PlaybackInfo");
    Some(match session.refused.as_ref()? {
        Refused::Answer(PlaybackOpenFailure::Refusal { refusal }) => PlaybackFailure::Refusal { refusal: *refusal },
        Refused::Answer(PlaybackOpenFailure::NoMediaSource { jellyfin_error_code }) => PlaybackFailure::Marker {
            marker: PlaybackFailureMarker::NoMediaSource,
            jellyfin_error_code: jellyfin_error_code.clone(),
        },
        Refused::Answer(PlaybackOpenFailure::Request { status }) => request(*status, negotiation()),
        Refused::Code(code) => request(refusal_status(code), negotiation()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mpv_accuses_itself_a_format_or_nobody() {
        for code in MPV_ENGINE_ERRORS {
            assert_eq!(
                mpv_code(Some(code)),
                marker(PlaybackFailureMarker::EngineFailed),
                "{code}"
            );
        }
        let kind = |code| match mpv_code(code) {
            PlaybackFailure::Engine { failure } => (failure.kind, failure.message),
            other => panic!("{other:?}"),
        };
        assert_eq!(kind(Some(-13)), (None, Some("loading failed".to_owned())));
        assert_eq!(
            kind(Some(-17)),
            (
                Some(PlaybackFailureKind::Decode),
                Some("unrecognized file format".to_owned())
            )
        );
        assert_eq!(kind(Some(-9)), (None, Some("mpv error -9".to_owned())));
        assert_eq!(kind(None), (None, Some(String::new())));
    }

    #[test]
    fn a_replaced_opening_and_a_vanished_file_say_nothing() {
        assert_eq!(player_failure(&PlayerFault::Replaced), None);
        assert_eq!(player_failure(&PlayerFault::MissingFile), None);
        assert!(player_failure(&PlayerFault::StreamLost).is_some());
    }
}
