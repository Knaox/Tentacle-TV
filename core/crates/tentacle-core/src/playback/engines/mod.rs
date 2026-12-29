//! Les MOTEURS de lecture : ce que chacun décode, déclaré une fois.

mod capabilities;
pub mod disk_reserve;
mod handheld_core;
pub mod seek_landing;
mod web_open;

pub use capabilities::{
    EngineCapabilities, HdrOverride, HdrSupport, SegmentContainer, avplayer_engine, exoplayer_engine, mpv_engine,
    readable_range_types, safe_fallback_engine, shared_engine, with_hdr,
};
pub use handheld_core::handheld_core_options;
pub use web_open::{WebDecodeProbe, open_web_engine};

#[cfg(test)]
mod tests;
