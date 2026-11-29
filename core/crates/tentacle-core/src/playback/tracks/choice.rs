//! Le choix de pistes qu'exprime un changement EXPLICITE dans le lecteur — des
//! LANGUES, jamais des index (ils changent entre lecture directe et
//! transcodage, et les pistes externes sont décalées en lecture locale), et le
//! mode de sous-titres déduit de la piste retenue (forcés, « signs », complets).
//!
//! Portage à l'identique de `itemTrackChoiceFromStreams` (`trackChoice.ts`,
//! shared) : la règle du web (`useRememberItemTracks`), partagée avec le mobile.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::track_titles::{title_says_forced, title_says_signs};

/// Un flux d'un média, tel que Jellyfin le décrit (`MediaStream` de
/// `types/media.ts` : seuls les champs lus par les règles des pistes).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "PascalCase", default)]
#[ts(export, optional_fields = nullable)]
pub struct TrackMediaStream {
    /// `Video`, `Audio`, `Subtitle` — et ce que Jellyfin range d'autre (`EmbeddedImage`, `Data`…).
    #[serde(rename = "Type")]
    pub kind: Option<String>,
    pub index: Option<f64>,
    pub language: Option<String>,
    pub title: Option<String>,
    pub display_title: Option<String>,
    pub is_forced: Option<bool>,
}

/// Le mode de sous-titres retenu. ⚠️ Valeurs rangées : elles ne se renomment pas.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum ItemTrackChoiceMode {
    None,
    Always,
    Forced,
    Signs,
}

/// Ce qu'on retient d'un choix : deux langues et un mode.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ItemTrackChoice {
    pub audio_lang: Option<String>,
    pub subtitle_lang: Option<String>,
    pub subtitle_mode: ItemTrackChoiceMode,
}

/// Le choix que disent ces index dans ces flux. Un index inconnu ne casse
/// rien : pas de langue ; sans sous-titre (`None`, ou un index négatif), le
/// mode « none ».
pub fn item_track_choice_from_streams(
    streams: &[TrackMediaStream],
    audio_index: f64,
    subtitle_index: Option<f64>,
) -> ItemTrackChoice {
    let stream_of = |kind: &str, index: f64| {
        streams
            .iter()
            .find(|stream| stream.kind.as_deref() == Some(kind) && stream.index == Some(index))
    };
    let audio_lang = stream_of("Audio", audio_index).and_then(|stream| stream.language.clone());
    let Some(subtitle_index) = subtitle_index.filter(|index| index.is_nan() || *index >= 0.0) else {
        return ItemTrackChoice {
            audio_lang,
            subtitle_lang: None,
            subtitle_mode: ItemTrackChoiceMode::None,
        };
    };
    let subtitle = stream_of("Subtitle", subtitle_index);
    // Le titre et le libellé composé de Jellyfin, ceux qui disent quelque chose.
    let title = subtitle
        .iter()
        .flat_map(|stream| [stream.title.as_deref(), stream.display_title.as_deref()])
        .flatten()
        .filter(|text| !text.is_empty())
        .collect::<Vec<&str>>()
        .join(" ");
    let forced = subtitle.is_some_and(|stream| stream.is_forced == Some(true)) || title_says_forced(&title);
    let subtitle_mode = if title_says_signs(&title) {
        ItemTrackChoiceMode::Signs
    } else if forced {
        ItemTrackChoiceMode::Forced
    } else {
        ItemTrackChoiceMode::Always
    };
    ItemTrackChoice {
        audio_lang,
        subtitle_lang: subtitle.and_then(|stream| stream.language.clone()),
        subtitle_mode,
    }
}
