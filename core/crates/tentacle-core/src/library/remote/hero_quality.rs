//! Les PUCES DE QUALITÉ de la bannière de l'accueil — `HeroMetaLine` de l'ancien web
//! (`QualityChips` en densité pleine, `LanguagePill` à quatre langues), d'après
//! `extractMediaQuality` (shared `utils/mediaQuality.ts`) : la définition (4K, 1080P,
//! 720P), UNE plage (Vision, sinon HDR), Atmos, puis les langues des pistes audio
//! (VF, VFQ, EN, JP… ; VOSTFR en tête sans piste française mais avec des sous-titres
//! français). Un épisode porte déjà sa qualité dans son sur-titre : rien pour lui.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::jellyfin::models::{MediaItem, MediaStream};
use crate::library::cards::quality::{QualityBadgeKind, default_media_streams, quality_badges_of_streams};

/// Une puce de la bannière ; `accent` : celle du 4K (l'accent de la marque).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HeroChip {
    pub text: String,
    pub accent: bool,
}

/// La pastille des langues : « VF · EN », et ses noms entiers pour l'infobulle.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HeroLanguages {
    pub text: String,
    pub full: String,
}

/// Les langues montrées au plus (`LanguagePill max={4}`).
const LANGUAGES_SHOWN: usize = 4;

/// Langue ISO 639 → jeton et nom entier (`LANGUAGE_TO_COUNTRY` puis `COUNTRY_TO_AUDIO`).
fn audio_label(language: &str) -> Option<(&'static str, &'static str)> {
    let lang: String = language.to_lowercase().chars().take(3).collect();
    let short: String = lang.chars().take(2).collect();
    let of = |code: &str| -> Option<(&'static str, &'static str)> {
        Some(match code {
            "fra" | "fre" | "fr" => ("VF", "Français"),
            "eng" | "en" => ("EN", "Anglais"),
            "jpn" | "ja" | "jap" => ("JP", "Japonais"),
            "spa" | "es" => ("ES", "Espagnol"),
            "ger" | "deu" | "de" => ("DE", "Allemand"),
            "ita" | "it" => ("IT", "Italien"),
            "por" | "pt" => ("PT", "Portugais"),
            "kor" | "ko" => ("KR", "Coréen"),
            "chi" | "zho" | "zh" => ("ZH", "Chinois"),
            "rus" | "ru" => ("RU", "Russe"),
            "ara" | "ar" => ("AR", "Arabe"),
            "hin" | "hi" => ("HI", "Hindi"),
            "nld" | "dut" | "nl" => ("NL", "Néerlandais"),
            "pol" | "pl" => ("PL", "Polonais"),
            "tur" | "tr" => ("TR", "Turc"),
            "swe" | "sv" => ("SV", "Suédois"),
            "nor" | "no" | "nb" => ("NO", "Norvégien"),
            "dan" | "da" => ("DA", "Danois"),
            "fin" | "fi" => ("FI", "Finnois"),
            _ => return None,
        })
    };
    of(&lang).or_else(|| of(&short))
}

fn is_french_canadian(stream: &MediaStream) -> bool {
    let probe = format!(
        "{} {}",
        stream.display_title.as_deref().unwrap_or(""),
        stream.title.as_deref().unwrap_or("")
    )
    .to_lowercase();
    probe.split(|c: char| !c.is_alphanumeric() && c != 'é').any(|word| {
        word.starts_with("canad")
            || word.starts_with("québec")
            || word.starts_with("quebec")
            || word.starts_with("vfq")
            || word == "qc"
    })
}

fn has_french_subtitle(streams: &[MediaStream]) -> bool {
    streams.iter().any(|stream| {
        stream.r#type.as_deref() == Some("Subtitle")
            && ["fr", "fra", "fre"].iter().any(|code| {
                stream
                    .language
                    .as_deref()
                    .unwrap_or("")
                    .to_lowercase()
                    .starts_with(code)
            })
    })
}

/// Les langues des pistes audio, la piste par défaut d'abord, sans doublon (`extractAudioLabels`).
pub fn audio_labels(streams: &[MediaStream]) -> Vec<(String, String)> {
    let mut audios: Vec<&MediaStream> = streams
        .iter()
        .filter(|stream| {
            stream.r#type.as_deref() == Some("Audio") && stream.language.as_deref().is_some_and(|l| !l.is_empty())
        })
        .collect();
    // Tri stable : la piste par défaut en tête, l'ordre des autres gardé.
    audios.sort_by_key(|stream| !stream.is_default.unwrap_or(false));
    let mut out: Vec<(String, String)> = Vec::new();
    for stream in audios {
        let Some((token, full)) = audio_label(stream.language.as_deref().unwrap_or("")) else {
            continue;
        };
        let (token, full) = if token == "VF" && is_french_canadian(stream) {
            ("VFQ", "Français (Québec)")
        } else {
            (token, full)
        };
        if out.iter().any(|(seen, _)| seen == token) {
            continue;
        }
        out.push((token.to_owned(), full.to_owned()));
    }
    let french = out.iter().any(|(token, _)| token == "VF" || token == "VFQ");
    if !french && has_french_subtitle(streams) {
        out.insert(
            0,
            ("VOSTFR".to_owned(), "Version originale sous-titrée français".to_owned()),
        );
    }
    out
}

/// Les puces de qualité et la pastille des langues d'un titre de la bannière.
pub fn hero_quality(item: &MediaItem) -> (Vec<HeroChip>, Option<HeroLanguages>) {
    if item.r#type == "Episode" {
        return (Vec::new(), None);
    }
    let Some(streams) = default_media_streams(item) else {
        return (Vec::new(), None);
    };
    let chip = |text: &str, accent: bool| HeroChip {
        text: text.to_owned(),
        accent,
    };
    let mut chips = Vec::new();
    let width = streams
        .iter()
        .find(|stream| stream.r#type.as_deref() == Some("Video"))
        .and_then(|video| video.width)
        .unwrap_or(0);
    match width {
        3840.. => chips.push(chip("4K", true)),
        1920.. => chips.push(chip("1080P", false)),
        1280.. => chips.push(chip("720P", false)),
        _ => {}
    }
    for badge in quality_badges_of_streams(streams) {
        match badge.kind {
            QualityBadgeKind::DolbyVision => chips.push(chip("Vision", false)),
            QualityBadgeKind::Hdr10Plus | QualityBadgeKind::Hdr10 | QualityBadgeKind::Hdr => {
                chips.push(chip("HDR", false))
            }
            QualityBadgeKind::DolbyAtmos => chips.push(chip("Atmos", false)),
            QualityBadgeKind::FourK => {}
        }
    }
    let labels: Vec<(String, String)> = audio_labels(streams).into_iter().take(LANGUAGES_SHOWN).collect();
    let languages = (!labels.is_empty()).then(|| HeroLanguages {
        text: labels
            .iter()
            .map(|(token, _)| token.as_str())
            .collect::<Vec<_>>()
            .join(" · "),
        full: labels
            .iter()
            .map(|(_, full)| full.as_str())
            .collect::<Vec<_>>()
            .join(", "),
    });
    (chips, languages)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn item(value: serde_json::Value) -> MediaItem {
        serde_json::from_value(value).expect("titre")
    }

    #[test]
    fn la_definition_la_plage_et_les_langues() {
        let film = item(
            json!({ "Id": "f", "Name": "F", "Type": "Movie", "MediaSources": [{ "MediaStreams": [
            { "Type": "Video", "Width": 1280, "Height": 720 },
            { "Type": "Audio", "Language": "eng", "IsDefault": true },
            { "Type": "Audio", "Language": "fre", "DisplayTitle": "French - VFQ" },
            { "Type": "Subtitle", "Language": "fre" },
        ] }] }),
        );
        let (chips, languages) = hero_quality(&film);
        assert_eq!(
            chips,
            vec![HeroChip {
                text: "720P".into(),
                accent: false
            }]
        );
        let languages = languages.expect("langues");
        assert_eq!(languages.text, "EN · VFQ");
    }

    #[test]
    fn vostfr_sans_piste_francaise_et_rien_pour_un_episode() {
        let film = item(
            json!({ "Id": "f", "Name": "F", "Type": "Movie", "MediaSources": [{ "MediaStreams": [
            { "Type": "Video", "Width": 3840 },
            { "Type": "Audio", "Language": "jpn" },
            { "Type": "Subtitle", "Language": "fra" },
        ] }] }),
        );
        let (chips, languages) = hero_quality(&film);
        assert_eq!(
            chips[0],
            HeroChip {
                text: "4K".into(),
                accent: true
            }
        );
        assert_eq!(languages.expect("langues").text, "VOSTFR · JP");
        let episode = item(
            json!({ "Id": "e", "Name": "E", "Type": "Episode", "MediaSources": [{ "MediaStreams": [
            { "Type": "Video", "Width": 3840 },
        ] }] }),
        );
        assert_eq!(hero_quality(&episode), (Vec::new(), None));
    }
}
