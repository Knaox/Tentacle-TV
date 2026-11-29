//! La LECTURE LOCALE d'un titre gardé : ses segments relus, sa progression,
//! ses side-cars, le classement d'un échec, et le nom de ses pistes.

mod lang_names;
mod lang_subtags;
mod local_segments;
mod local_track_labels;
mod local_track_names;
mod playback_failure;
mod progress;
mod side_car_names;
mod words;

pub use lang_names::{LANGUAGE_NAMES, language_display_name};
pub use lang_subtags::{LANGUAGE_CODE_GROUPS, primary_lang_subtag};
pub use local_segments::{OfflineLocalSegmentsItem, resolve_local_segments_payload};
pub use local_track_labels::{OfflineLocalTrackInput, format_local_track_label};
pub use local_track_names::{
    OfflineFileAudioHint, OfflineNativeAudioTrack, OfflineSnapshotStream, OfflineSubtitleMode, audio_streams_of,
    match_audio_streams, snapshot_track_label, subtitle_mode_of,
};
pub use playback_failure::{OfflinePlaybackFailure, OfflinePlaybackFailureKind, classify_local_playback_failure};
pub use progress::{DEFAULT_WATCHED_THRESHOLD, OfflineLocalPlaybackState, local_playback_state, watched_threshold};
pub use side_car_names::{OfflineParsedSideCar, parse_side_car_file_name};

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_tracks;
