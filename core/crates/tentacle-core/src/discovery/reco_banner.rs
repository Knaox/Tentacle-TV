//! Le bandeau d'état de « Pour vous » (`RecoStatusBanner.tsx`) : UN à la fois, le premier vrai gagne.

use serde_json::Value;

use super::reco_view::{RecoBanner, RecoRowView, flag};

/// Les rangées servies dans TOUS les états du moteur (`RECO_GLOBAL_ROW_KEYS`).
const GLOBAL_ROW_KEYS: [&str; 4] = ["trendingNow", "trending", "serverPulse", "bestOfLibrary"];

/// `RecoStatusBanner` : la clé TMDB absente prime, puis la perso coupée, puis les états de calcul.
pub(super) fn banner(page: &Value, rows: &[RecoRowView]) -> Option<RecoBanner> {
    let state = page.get("state").and_then(Value::as_str);
    let (cold, generating, refining) = (state == Some("cold"), flag(page, "generating"), flag(page, "refining"));
    let personal = rows
        .iter()
        .any(|row| row.for_you && !GLOBAL_ROW_KEYS.contains(&row.key.as_str()));
    if page.get("tmdbConfigured").and_then(Value::as_bool) == Some(false) {
        Some(RecoBanner::TmdbOff)
    } else if page.get("personalized").and_then(Value::as_bool) == Some(false) {
        Some(RecoBanner::Disabled)
    } else if cold && (generating || refining) {
        Some(RecoBanner::Generating)
    } else if cold {
        Some(RecoBanner::Cold)
    } else if flag(page, "exploring") {
        Some(RecoBanner::Exploring)
    } else if state == Some("warming") {
        Some(RecoBanner::Warming)
    } else if generating && !personal {
        Some(RecoBanner::Generating)
    } else if refining && !rows.is_empty() {
        Some(RecoBanner::Preliminary)
    } else {
        None
    }
}
