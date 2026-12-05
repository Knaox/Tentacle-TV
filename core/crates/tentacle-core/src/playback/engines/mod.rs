//! Les MOTEURS de lecture : ce que chacun décode, déclaré une fois.

mod capabilities;
pub mod disk_reserve;
pub mod seek_landing;
mod web_open;

pub use capabilities::{
    EngineCapabilities, HdrOverride, HdrSupport, SegmentContainer, avplayer_engine, exoplayer_engine, mpv_engine,
    readable_range_types, safe_fallback_engine, shared_engine, with_hdr,
};
pub use web_open::{WebDecodeProbe, open_web_engine};

#[cfg(test)]
mod tests;
