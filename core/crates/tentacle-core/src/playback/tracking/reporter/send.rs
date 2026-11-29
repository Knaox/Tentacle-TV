//! Ce que le rapporteur ENVOIE à Jellyfin — par le client de la session, donc
//! dans les deux modes : en direct, ou par le proxy du serveur Tentacle (les
//! chemins sont les mêmes).
//!
//! Portage de `sessionPost` et de `killActiveEncoding`
//! (`hooks/playbackTransport.ts`) et des deux questions du vidage
//! (`hooks/playbackOutboxFlush.ts`). Rien ici ne lève : un envoi raté rend
//! `false`, et personne n'est déconnecté pour un rapport refusé (`telemetry`).

use std::future::{Future, poll_fn};
use std::pin::pin;

use serde::Serialize;
use serde_json::Value;

use super::super::{OutboxLastPlayed, OutboxOwner, js_date_parse};
use crate::context::CoreContext;
use crate::host::LocalTask;
use crate::jellyfin::{JellyfinError, JellyfinRequest};

pub(super) const PLAYING_PATH: &str = "/Sessions/Playing";
pub(super) const PROGRESS_PATH: &str = "/Sessions/Playing/Progress";
pub(super) const STOPPED_PATH: &str = "/Sessions/Playing/Stopped";
const ACTIVE_ENCODINGS_PATH: &str = "/Videos/ActiveEncodings";

/// Le compte et l'appareil de la session ; `None` sans session.
pub(super) fn owner_of(context: &CoreContext) -> Option<OutboxOwner> {
    let session = context.session.current()?;
    Some(OutboxOwner {
        user_id: session.user.id.clone(),
        device_id: session.jellyfin.identity.device_id.clone(),
    })
}

/// Poste un rapport de session ; vrai si un serveur l'a PRIS (2xx) — la file
/// persistée ne retire un arrêt qu'à cette condition.
pub(super) async fn session_post(context: &CoreContext, path: &str, body: &impl Serialize) -> bool {
    let Ok(jellyfin) = context.jellyfin() else {
        return false;
    };
    jellyfin
        .execute(JellyfinRequest::post(path).json(body).telemetry())
        .await
        .is_ok()
}

/// Arrête un transcodage (le ffmpeg de cette session de lecture) ; sans
/// session de lecture, rien ne part. Vrai si Jellyfin l'a pris.
pub(super) async fn kill_encoding(context: &CoreContext, play_session_id: Option<&str>) -> bool {
    let Some(play_session_id) = play_session_id.filter(|id| !id.is_empty()) else {
        return false;
    };
    let Ok(jellyfin) = context.jellyfin() else {
        return false;
    };
    let device_id = jellyfin.access().identity.device_id.clone();
    let request = JellyfinRequest::delete(ACTIVE_ENCODINGS_PATH)
        .query("deviceId", device_id)
        .query("playSessionId", play_session_id)
        .telemetry();
    jellyfin.execute(request).await.is_ok()
}

/// La dernière lecture d'un titre connue de Jellyfin, pour le vidage : une
/// lecture plus récente que le rapport le rend périmé.
pub(super) async fn last_played(context: &CoreContext, user_id: &str, item_id: &str) -> OutboxLastPlayed {
    let Ok(jellyfin) = context.jellyfin() else {
        return OutboxLastPlayed::Unreachable;
    };
    let request = JellyfinRequest::get(format!("/Users/{user_id}/Items/{item_id}")).telemetry();
    let response = match jellyfin.send(request).await {
        Ok(response) => response,
        Err(JellyfinError::NotFound) => return OutboxLastPlayed::Gone,
        Err(_) => return OutboxLastPlayed::Unreachable,
    };
    // Une réponse vide ne dit rien du titre : jamais lu.
    if response.status == 204 || response.body.is_empty() {
        return OutboxLastPlayed::Never;
    }
    // Un corps qui n'est pas du JSON levait dans le TypeScript : serveur muet.
    let Some(item) = response.json::<Value>() else {
        return OutboxLastPlayed::Unreachable;
    };
    let at = match item.pointer("/UserData/LastPlayedDate").and_then(Value::as_str) {
        Some(iso) if !iso.is_empty() => js_date_parse(iso),
        _ => f64::NAN,
    };
    if at.is_finite() {
        OutboxLastPlayed::At { at }
    } else {
        OutboxLastPlayed::Never
    }
}

/// Mène `main` au bout en faisant avancer `side` AVANT lui à chaque tour : ce
/// que `side` envoie part le premier, mais `main` ne l'attend pas. Rend ce que
/// rend `main`, et ce qu'il reste de `side` s'il n'a pas fini (à confier à une
/// tâche de fond).
pub(super) async fn ahead_of<T>(side: LocalTask, main: impl Future<Output = T>) -> (T, Option<LocalTask>) {
    let mut side = Some(side);
    let mut main = pin!(main);
    let value = poll_fn(|cx| {
        if let Some(task) = side.as_mut()
            && task.as_mut().poll(cx).is_ready()
        {
            side = None;
        }
        main.as_mut().poll(cx)
    })
    .await;
    (value, side)
}
