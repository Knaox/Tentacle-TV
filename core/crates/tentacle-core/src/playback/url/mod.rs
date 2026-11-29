//! Les URL de flux : celles que le client fabrique, et le palier posé sur celles que rend Jellyfin.
//!
//! Chaque règle est le portage à l'identique de sa règle TypeScript
//! (`packages/api-client/src/jellyfin/`), prouvé par les cas communs
//! `core/parity/playback/url.*.cases.json`.

mod query;
mod stream_url;
mod transcoding_url;

pub use query::StreamUrlParams;
pub use stream_url::{StreamUrlContext, StreamUrlOptions, build_hls_url, build_stream_url, build_subtitle_url};
pub use transcoding_url::{apply_transcode_target, fit_server_capped_transcode};

#[cfg(test)]
mod tests_stream_url;
#[cfg(test)]
mod tests_transcoding_url;
