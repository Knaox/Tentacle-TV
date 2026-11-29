//! Le `Retry-After` d'un serveur qui PRÉPARE : la file du hors ligne en masse
//! d'une extension (lot « sq » du 28/10) prépare un titre à la fois et
//! répond 503 + `Retry-After` tant qu'il n'est pas prêt. Le moteur relance À
//! L'HEURE DITE, sans compter d'échec — l'échelle 5 s → 5 min ne ferait que
//! redemander à un serveur qui a déjà répondu.
//!
//! Portage à l'identique de `core/retryAfter.ts` : secondes ou date HTTP
//! (RFC 9110 § 10.2.3) ; bornée — au moins une seconde, au plus six heures.
//!
//! Une date SANS fuseau (la forme asctime, que la RFC n'envoie plus) se lit
//! en JavaScript dans le fuseau de l'APPAREIL, que le cœur ne connaît pas :
//! `server_wait_ms` la lit en UTC — ce que veut la RFC, et ce que rend V8 sur
//! un appareil en UTC ; `server_wait_ms_in_zone` reçoit le décalage de
//! l'appareil pour qui veut la lecture de JavaScript à la lettre.

use crate::offline::rules::js_date::js_date_parse;
use crate::offline::rules::js_math::{js_max, js_min};
use crate::text::js_trim;

const MIN_MS: f64 = 1_000.0;
const MAX_MS: f64 = 6.0 * 60.0 * 60_000.0;
const SERVICE_UNAVAILABLE: f64 = 503.0;

/// L'attente demandée par le serveur ; `retry_after` : la valeur de l'en-tête
/// `retry-after` (`None` : absent). Une date sans fuseau est lue en UTC.
pub fn server_wait_ms(status: f64, retry_after: Option<&str>, now_ms: f64) -> Option<f64> {
    server_wait_ms_in_zone(status, retry_after, now_ms, 0.0)
}

/// La même, pour un appareil dont l'heure locale avance de `local_offset_ms`
/// sur l'UTC (`-getTimezoneOffset()` en millisecondes).
pub fn server_wait_ms_in_zone(
    status: f64,
    retry_after: Option<&str>,
    now_ms: f64,
    local_offset_ms: f64,
) -> Option<f64> {
    if status != SERVICE_UNAVAILABLE {
        return None;
    }
    let raw = retry_after.map(js_trim).filter(|raw| !raw.is_empty())?;
    let ms = if raw.bytes().all(|byte| byte.is_ascii_digit()) {
        // `Number("…")` d'une suite de chiffres : le flottant le plus proche, l'infini au-delà.
        raw.parse::<f64>().unwrap_or(f64::INFINITY) * 1_000.0
    } else {
        let date = js_date_parse(raw)?;
        let at = if date.local { date.ms - local_offset_ms } else { date.ms };
        at - now_ms
    };
    Some(js_min(js_max(ms, MIN_MS), MAX_MS))
}
