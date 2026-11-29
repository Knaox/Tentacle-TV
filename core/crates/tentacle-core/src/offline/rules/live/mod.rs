//! Le SUIVI EN DIRECT d'un transfert (Live Activity, notification) : la fin
//! lissée, et la barre qui avance seule.

mod live_bar;
mod live_estimate;

pub use live_bar::{OfflineLiveBarContent, live_bar_start_ms};
pub use live_estimate::{
    LIVE_ESTIMATE_TAU_MS, LIVE_PUBLISH_MIN_SHIFT_MS, LIVE_PUBLISH_SHIFT_RATIO, OfflineLiveEstimate, next_live_estimate,
    should_publish_estimate,
};

#[cfg(test)]
mod tests;
