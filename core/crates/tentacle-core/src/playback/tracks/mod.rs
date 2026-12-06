//! Les PISTES : audio et sous-titres choisis par défaut, mémoire d'un choix, sous-titres (VTT, SRT, balises).
//!
//! Chaque fichier est le portage à l'identique d'une règle TypeScript, prouvé
//! par les cas communs `core/parity/playback/tracks.*.cases.json`. `js_text` :
//! ce que les expressions régulières d'origine cherchent, écrit à la main ;
//! `subtitles` : les sous-titres.

mod choice;
mod description;
mod js_text;
mod lang_match;
mod languages;
mod local_pick;
pub mod native;
mod option_line;
mod resolve;
mod scope;
mod stream_languages;
pub mod subtitles;
mod track_titles;

pub use choice::{ItemTrackChoice, ItemTrackChoiceMode, TrackMediaStream, item_track_choice_from_streams};
pub use description::{TrackDescription, TrackWords, describe_track, trailing_codec};
pub use lang_match::{lang_matches, parse_variant, variant_matches_title};
pub use languages::{
    LANGUAGES, ORIGINAL_AUDIO_LANG, SUBTITLE_MODES, SubtitleMode, SubtitleModeOption, TrackLanguageOption,
};
pub use local_pick::{LocalSubtitlePick, LocalTrack, LocalTrackPick, local_track_pick};
pub use option_line::{TrackLine, parse_track_label, track_line};
pub use resolve::{
    AudioTrackInfo, SubtitleTrackInfo, TrackLibraryPreference, TrackResolution, original_audio_index,
    resolve_media_tracks,
};
pub use scope::{ScopedItem, TrackPrefScope, series_id_of, track_pref_scope};
pub use stream_languages::{
    TrackStreamKind, language_name_without_intl, normalize_language_code, stream_language_codes,
    stream_languages_without_intl,
};
pub use subtitles::{
    SubtitleAnchor, SubtitleCue, SubtitleSegment, TokenizedCueText, cue_at, cue_index_at, parse_vtt_cues, sanitize_vtt,
    srt_to_vtt, tokenize_cue_text,
};
pub use track_titles::{title_says_forced, title_says_signs};

#[cfg(test)]
mod tests;
