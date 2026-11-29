//! Le code saison/épisode — « S2 · E5 » ou « S02E05 ».
//!
//! Portage à l'identique de `utils/episodeCode.ts` (shared), dont le libellé
//! de l'épisode suivant a besoin.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::playback::js_number::{js_length, js_number_string};

/// - `dot` : « S2 · E5 », compact — les boutons Reprendre ;
/// - `padded` : « S02E05 », technique — listes denses, libellés historiques.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum EpisodeCodeStyle {
    #[default]
    Dot,
    Padded,
}

/// `String(value).padStart(2, "0")`.
pub(super) fn pad_start_2(value: f64) -> String {
    let text = js_number_string(value);
    if js_length(&text) < 2 { format!("0{text}") } else { text }
}

pub fn format_episode_code(season: Option<f64>, episode: Option<f64>, style: EpisodeCodeStyle) -> String {
    match style {
        EpisodeCodeStyle::Padded => format!(
            "S{}E{}",
            pad_start_2(season.unwrap_or(0.0)),
            pad_start_2(episode.unwrap_or(0.0))
        ),
        EpisodeCodeStyle::Dot => {
            let part = |value: Option<f64>| value.map_or_else(|| "?".to_owned(), js_number_string);
            format!("S{} · E{}", part(season), part(episode))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_styles_are_written_as_the_typescript_writes_them() {
        assert_eq!(
            format_episode_code(Some(2.0), Some(5.0), EpisodeCodeStyle::Padded),
            "S02E05"
        );
        assert_eq!(
            format_episode_code(Some(12.0), Some(105.0), EpisodeCodeStyle::Padded),
            "S12E105"
        );
        assert_eq!(format_episode_code(None, None, EpisodeCodeStyle::Padded), "S00E00");
        assert_eq!(
            format_episode_code(Some(2.0), Some(5.0), EpisodeCodeStyle::Dot),
            "S2 · E5"
        );
        assert_eq!(
            format_episode_code(None, Some(5.0), EpisodeCodeStyle::default()),
            "S? · E5"
        );
    }
}
