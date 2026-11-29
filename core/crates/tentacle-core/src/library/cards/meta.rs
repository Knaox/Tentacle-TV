//! Les PUCES d'une carte au survol — `CardMetaOverlay` de l'ancien web (`MetaChips.tsx`) : en haut
//! à gauche, la qualité puis la pastille des langues. COMPACTE (une affiche, étroite) : UNE puce
//! qualité, la dominante (4K, sinon Vision, Atmos, HDR, 1080P, 720P), et deux langues au plus ;
//! PLEINE (une vignette) : toutes les puces de l'affiche de la fiche, trois langues. Rien quand le
//! titre ne porte pas ses flux, ou ne dit ni qualité ni langue.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::jellyfin::models::MediaItem;
use crate::library::cards::quality::default_media_streams;
use crate::library::detail::view_meta::{FicheChip, FicheLanguages, fiche_meta};
use crate::library::remote::hero_quality::audio_labels;

/// La priorité de la puce dominante d'une carte compacte (`QualityChips`, densité compacte).
const DOMINANT: [&str; 6] = ["4K", "Vision", "Atmos", "HDR", "1080P", "720P"];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "LibraryCardMeta")]
pub struct CardMeta {
    /// Les puces de qualité, dans l'ordre (le 4K est la seule en accent).
    pub quality: Vec<FicheChip>,
    /// La pastille des langues (« VF · EN ») et leurs noms entiers (infobulle).
    pub languages: Option<FicheLanguages>,
}

/// Les puces d'une carte ; `None` : rien à dire (pas de flux, ni qualité ni langue).
pub fn card_meta(item: &MediaItem, compact: bool) -> Option<CardMeta> {
    let streams = default_media_streams(item).filter(|streams| !streams.is_empty())?;
    let chips = fiche_meta(item).poster_chips;
    let quality = if compact {
        DOMINANT
            .iter()
            .find_map(|wanted| chips.iter().find(|chip| chip.text == *wanted))
            .cloned()
            .into_iter()
            .collect()
    } else {
        chips
    };
    let labels: Vec<(String, String)> = audio_labels(streams)
        .into_iter()
        .take(if compact { 2 } else { 3 })
        .collect();
    let join = |pick: fn(&(String, String)) -> &str, separator: &str| {
        labels.iter().map(pick).collect::<Vec<_>>().join(separator)
    };
    let languages = (!labels.is_empty()).then(|| FicheLanguages {
        text: join(|label| label.0.as_str(), " · "),
        full: join(|label| label.1.as_str(), ", "),
    });
    (!quality.is_empty() || languages.is_some()).then_some(CardMeta { quality, languages })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn item(streams: serde_json::Value) -> MediaItem {
        serde_json::from_value(json!({
            "Id": "f", "Name": "F", "Type": "Movie",
            "MediaSources": [{ "MediaStreams": streams }],
        }))
        .expect("titre")
    }

    #[test]
    fn a_poster_keeps_the_dominant_quality_and_two_languages() {
        let film = item(json!([
            { "Type": "Video", "Width": 3840, "Height": 2160, "VideoRangeType": "DOVI" },
            { "Type": "Audio", "Language": "fre", "IsDefault": true },
            { "Type": "Audio", "Language": "eng" },
            { "Type": "Audio", "Language": "ger" },
        ]));
        let compact = card_meta(&film, true).expect("des puces");
        assert_eq!(compact.quality.len(), 1);
        assert_eq!(compact.quality[0].text, "4K");
        assert!(compact.quality[0].accent);
        let full = card_meta(&film, false).expect("des puces");
        assert!(full.quality.len() >= 2, "{:?}", full.quality);
        let two = compact.languages.expect("langues").text;
        assert_eq!(two.split(" · ").count(), 2);
    }

    #[test]
    fn nothing_to_say_without_streams_or_facts() {
        let bare: MediaItem =
            serde_json::from_value(json!({ "Id": "s", "Name": "S", "Type": "Series" })).expect("titre");
        assert_eq!(card_meta(&bare, true), None);
        let silent = item(json!([{ "Type": "Video", "Width": 640, "Height": 360 }]));
        assert_eq!(card_meta(&silent, true), None);
    }
}
