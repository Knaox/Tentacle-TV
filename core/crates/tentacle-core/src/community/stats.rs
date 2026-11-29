//! Les STATISTIQUES de visionnage du compte (serveur seulement :
//! `GET /api/stats/me`, contrat gelé) — l'appel de `useViewingStats.ts`, relayé.
//! La mise en forme (badges, habitudes, phrases) reste à porter : `viewingStats/` (shared).

use serde_json::Value;

use crate::context::CoreContext;
use crate::door::Refusal;

/// Une période (`week`, `month`, `year`, `all`…), dans la langue et le fuseau de l'appareil.
pub async fn mine(
    context: &CoreContext,
    period: &str,
    lang: &str,
    time_zone: &str,
    refresh: bool,
) -> Result<Value, Refusal> {
    let mut query = vec![("period", period), ("lang", lang), ("tz", time_zone)];
    if refresh {
        query.push(("refresh", "1"));
    }
    Ok(context.tentacle()?.get_with("/api/stats/me", &query).await?)
}
