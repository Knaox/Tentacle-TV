//! LE COMPTE RENDU d'une bande-annonce au serveur : une ligne de son journal par lecture (`trailerReportBody`).

use serde_json::json;

use super::trailer_stream::RelayedPlayback;
use crate::context::CoreContext;
use crate::host::HttpMethod;

const REPORT_PATH: &str = "/api/trailers/report";
const MAX_REPORT_MS: f64 = 600_000.0;
const MAX_REASON: usize = 200;

/// Le compte rendu d'une lecture au serveur : la première image, ou l'échec et sa raison. Perdu, il ne gêne personne.
pub async fn report(context: &CoreContext, playback: &RelayedPlayback, ms: f64, failure: Option<&str>) {
    let Ok(server) = context.tentacle() else { return };
    let mut body = match playback {
        RelayedPlayback::Youtube { yt_id } => json!({ "ytId": yt_id }),
        RelayedPlayback::Dailymotion { video_id } => json!({ "dmId": video_id }),
    };
    body["ok"] = json!(failure.is_none());
    body["ms"] = json!(if ms.is_finite() {
        ms.clamp(0.0, MAX_REPORT_MS).round()
    } else {
        0.0
    });
    if let Some(reason) = failure {
        body["reason"] = json!(reason.chars().take(MAX_REASON).collect::<String>());
    }
    let request = server.request(HttpMethod::Post, REPORT_PATH, &[]).json(&body);
    let _ = server.send(request, REPORT_PATH).await;
}
