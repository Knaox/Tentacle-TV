//! DAILYMOTION sans le serveur : ses métadonnées, publiques, donnent deux maîtres HLS — l'un sans publicité, le seul
//! qu'on lit, l'autre avec. Leurs adresses sont signées pour l'appareil qui les demande : c'est lui qui les lit. Portage de
//! l'ancien `dailymotionDirect.ts` du mobile ; la même règle que `dailymotionSource.ts` du serveur.

use serde_json::Value;

use crate::context::CoreContext;
use crate::host::HttpRequest;

const DAILYMOTION_METADATA: &str = "https://www.dailymotion.com/player/metadata/video/";
const DAILYMOTION_TIMEOUT_MS: u32 = 8_000;
const DAILYMOTION_MAX_BYTES: usize = 512 * 1024;

/// Le maître sans publicité des métadonnées de Dailymotion (`pickDailymotionMaster`) ; protégée, retirée : aucun.
pub fn dailymotion_master(metadata: &Value) -> Option<String> {
    let set = |field: &str| metadata.get(field).and_then(Value::as_bool) == Some(true);
    if metadata.get("error").is_some_and(Value::is_object) || set("is_password_protected") || set("private") {
        return None;
    }
    let lists = metadata.pointer("/qualities/auto")?.as_array()?;
    lists.iter().find_map(|quality| {
        let url = quality.get("url").and_then(Value::as_str)?;
        let host = url.strip_prefix("https://")?.split('/').next()?;
        let hls = quality.get("type").is_none_or(|kind| {
            kind.as_str()
                .is_some_and(|kind| kind.to_lowercase().contains("mpegurl"))
        });
        (host.ends_with(".dailymotion.com") && hls).then(|| url.to_owned())
    })
}

/// Le maître sans publicité, demandé par l'appareil ; `None` : à demander au relais du serveur.
pub async fn dailymotion_direct(context: &CoreContext, video_id: &str) -> Option<String> {
    let request = HttpRequest::get(format!("{DAILYMOTION_METADATA}{video_id}"))
        .timeout(DAILYMOTION_TIMEOUT_MS)
        .max_response(DAILYMOTION_MAX_BYTES);
    let response = context.host.http.send(request).await.ok()?;
    if !response.is_success() {
        return None;
    }
    dailymotion_master(&serde_json::from_slice(&response.body).ok()?)
}
