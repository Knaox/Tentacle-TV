//! Les TEMPS de l'aperçu de bande-annonce — une source, portée à l'identique
//! de `packages/shared/src/trailers/preview/previewTiming.ts` (les raisons de
//! chaque valeur y sont écrites). Un téléviseur en pose d'autres sur la même
//! machine : la forme est la même, élargie aux nombres.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::discovery::trailers::{
    TrailerPreviewPace, WEB_TRAILER_PREVIEW_PACE, parse_trailer_preview_delay, trailer_preview_timing_for,
};

#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DiscoveryTrailerPreviewTiming")]
pub struct PreviewTiming {
    /// Survol continu au-delà duquel la demande part.
    pub intent_ms: f64,
    /// Et le pointeur arrêté sur la carte depuis ce temps.
    pub intent_still_ms: f64,
    /// Le mouvement (px CSS) en deçà duquel le pointeur est tenu pour arrêté.
    pub intent_move_px: f64,
    /// Révélation au plus tôt, depuis le début du survol.
    pub reveal_ms: f64,
    /// Où l'aperçu commence (s), et la durée en dessous de laquelle il part du début.
    pub start_offset_s: f64,
    pub start_offset_min_duration_s: f64,
    pub fetch_timeout_ms: f64,
    /// Du flux trouvé à la première image : au-delà, échec.
    pub ready_timeout_ms: f64,
    pub stall_timeout_ms: f64,
    /// Fondu de sortie : la vidéo reste montée jusqu'à sa fin.
    pub exit_ms: f64,
    pub audio_fade_in_ms: f64,
    pub volume: f64,
    pub failure_memory_ms: f64,
    pub stream_cache_max_ms: f64,
    pub rate_limit_default_ms: f64,
    pub rate_limit_min_ms: f64,
    pub rate_limit_max_ms: f64,
    pub transient_failure_ms: f64,
    pub timeout_retry_ms: f64,
    /// Refus passagers tolérés par cycle.
    pub max_retries: f64,
}

/// Les temps du produit (web et bureau) — `TRAILER_PREVIEW_TIMING`.
pub const TRAILER_PREVIEW_TIMING: PreviewTiming = PreviewTiming {
    intent_ms: 200.0,
    intent_still_ms: 100.0,
    intent_move_px: 6.0,
    reveal_ms: 600.0,
    start_offset_s: 4.0,
    start_offset_min_duration_s: 30.0,
    fetch_timeout_ms: 15_000.0,
    ready_timeout_ms: 8_000.0,
    stall_timeout_ms: 5_000.0,
    exit_ms: 240.0,
    audio_fade_in_ms: 400.0,
    volume: 0.6,
    failure_memory_ms: 600_000.0,
    stream_cache_max_ms: 3_600_000.0,
    rate_limit_default_ms: 2_000.0,
    rate_limit_min_ms: 1_000.0,
    rate_limit_max_ms: 10_000.0,
    transient_failure_ms: 10_000.0,
    timeout_retry_ms: 1_500.0,
    max_retries: 2.0,
};

impl Default for PreviewTiming {
    fn default() -> Self {
        TRAILER_PREVIEW_TIMING
    }
}

/// Les temps du SALON (Apple TV, Android TV) — tv-core `TV_TRAILER_PREVIEW_TIMING` :
/// la demande au focus tenu, pas de pointeur, le délai par défaut pour
/// rendez-vous, une sortie un peu plus vive, le son du salon.
pub const TV_TRAILER_PREVIEW_TIMING: PreviewTiming = PreviewTiming {
    intent_ms: 450.0,
    intent_still_ms: 0.0,
    reveal_ms: crate::discovery::trailers::DEFAULT_TRAILER_PREVIEW_DELAY,
    exit_ms: 220.0,
    volume: 0.7,
    ..TRAILER_PREVIEW_TIMING
};

/// Le pas du salon : jamais de demande sous 450 ms de focus, 350 ms d'avance.
pub const TV_TRAILER_PREVIEW_PACE: TrailerPreviewPace = TrailerPreviewPace {
    floor_ms: 450.0,
    lead_ms: 350.0,
};

/// Les délais offerts sur un téléviseur (le défaut et au-delà).
pub const TV_TRAILER_PREVIEW_DELAYS: &[f64] = &[800.0, 1200.0, 2000.0];

/// D'où vient l'aperçu : le survol (web, bureau) ou le focus (téléviseurs).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DiscoveryPreviewProfile")]
pub enum PreviewProfile {
    Web,
    Tv,
}

/// Les temps d'une plateforme au délai CHOISI (gardé en texte ou en nombre) —
/// `trailerPreviewTimingFor` (web) et tv-core `tvTrailerPreviewTiming`.
pub fn profile_timing(profile: PreviewProfile, delay_ms: &Value) -> PreviewTiming {
    let (base, pace, delay) = match profile {
        PreviewProfile::Web => (TRAILER_PREVIEW_TIMING, WEB_TRAILER_PREVIEW_PACE, delay_ms.clone()),
        PreviewProfile::Tv => (
            TV_TRAILER_PREVIEW_TIMING,
            TV_TRAILER_PREVIEW_PACE,
            Value::from(parse_trailer_preview_delay(delay_ms, TV_TRAILER_PREVIEW_DELAYS)),
        ),
    };
    let base_value = serde_json::to_value(base).unwrap_or(Value::Null);
    serde_json::from_value(trailer_preview_timing_for(&base_value, &delay, pace)).unwrap_or(base)
}
