//! LES FAITS DE LA SCÈNE que la fiche ne tire pas d'un champ nu — `DetailMetadata.tsx`,
//! `PremiumQualityBadges.tsx`, `CardMetaOverlay.tsx` de l'ancien web, d'après `extractMediaQuality` :
//! la durée telle qu'on l'écrit (« 1h 05min »), les puces de qualité de la ligne de faits
//! (définition — SD comprise —, UNE plage, Atmos, puis le canal son), celles posées sur l'affiche
//! (sans la SD) et la pastille des langues de ses pistes audio.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::jellyfin::models::{MediaItem, MediaStream};
use crate::library::cards::quality::{QualityBadgeKind, default_media_streams, quality_badges_of_streams};
use crate::library::remote::hero_quality::audio_labels;
use crate::library::remote::hero_text::format_duration;

/// Les langues montrées sur l'affiche de la fiche (`CardMetaOverlay`, densité pleine).
const POSTER_LANGUAGES: usize = 3;

/// Une puce de la fiche ; `accent` : le 4K ; `title` : son nom entier (infobulle).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "LibraryFicheChip")]
pub struct FicheChip {
    pub text: String,
    pub accent: bool,
    pub title: Option<String>,
}

/// La pastille des langues : « VF · EN », et leurs noms entiers pour l'infobulle.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "LibraryFicheLanguages")]
pub struct FicheLanguages {
    pub text: String,
    pub full: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "LibraryFicheMeta")]
pub struct FicheMeta {
    /// « 1h 05min », « 47min » ; rien pour une collection ni sans durée.
    pub runtime: Option<String>,
    /// La ligne de faits : définition (4K, 1080P, 720P, SD), Vision ou HDR, Atmos, puis 5.1 / 7.1.
    pub chips: Vec<FicheChip>,
    /// Sur l'affiche : les mêmes sans la SD ni le canal son.
    pub poster_chips: Vec<FicheChip>,
    /// La pastille des langues de l'affiche (« VF · EN »), trois au plus.
    pub languages: Option<FicheLanguages>,
}

fn chip(text: &str, accent: bool, title: Option<&str>) -> FicheChip {
    FicheChip {
        text: text.to_owned(),
        accent,
        title: title.map(str::to_owned),
    }
}

/// La définition d'après la largeur de l'image (`resolutionFromWidth`).
fn definition(streams: &[MediaStream]) -> Option<FicheChip> {
    let width = streams
        .iter()
        .find(|stream| stream.r#type.as_deref() == Some("Video"))
        .and_then(|video| video.width)
        .filter(|width| *width > 0)?;
    Some(match width {
        3840.. => chip("4K", true, Some("Ultra HD 4K")),
        1920.. => chip("1080P", false, None),
        1280.. => chip("720P", false, None),
        _ => chip("SD", false, None),
    })
}

/// Le canal son de la piste par défaut (`surroundFromChannels`).
fn surround(streams: &[MediaStream]) -> Option<FicheChip> {
    let audio = |stream: &&MediaStream| stream.r#type.as_deref() == Some("Audio");
    let track = streams
        .iter()
        .filter(audio)
        .find(|stream| stream.is_default == Some(true))
        .or_else(|| streams.iter().find(audio))?;
    match track.channels? {
        8.. => Some(chip("7.1", false, None)),
        6.. => Some(chip("5.1", false, None)),
        _ => None,
    }
}

/// Les faits de la scène d'un titre.
pub fn fiche_meta(item: &MediaItem) -> FicheMeta {
    let runtime = (item.r#type != "BoxSet")
        .then(|| format_duration(item.run_time_ticks))
        .flatten();
    let Some(streams) = default_media_streams(item).filter(|streams| !streams.is_empty()) else {
        return FicheMeta {
            runtime,
            ..FicheMeta::default()
        };
    };
    let definition = definition(streams);
    let mut range_and_sound = Vec::new();
    for badge in quality_badges_of_streams(streams) {
        match badge.kind {
            QualityBadgeKind::DolbyVision => range_and_sound.push(chip("Vision", false, Some("Dolby Vision"))),
            QualityBadgeKind::Hdr10Plus | QualityBadgeKind::Hdr10 | QualityBadgeKind::Hdr => {
                range_and_sound.push(chip("HDR", false, None))
            }
            QualityBadgeKind::DolbyAtmos => range_and_sound.push(chip("Atmos", false, Some("Dolby Atmos"))),
            QualityBadgeKind::FourK => {}
        }
    }
    let chips: Vec<FicheChip> = definition
        .iter()
        .cloned()
        .chain(range_and_sound.iter().cloned())
        .chain(surround(streams))
        .collect();
    let poster_chips: Vec<FicheChip> = definition
        .into_iter()
        .filter(|chip| chip.text != "SD")
        .chain(range_and_sound)
        .collect();
    let labels: Vec<(String, String)> = audio_labels(streams).into_iter().take(POSTER_LANGUAGES).collect();
    let join = |pick: fn(&(String, String)) -> &str, separator: &str| {
        labels.iter().map(pick).collect::<Vec<_>>().join(separator)
    };
    let languages = (!labels.is_empty()).then(|| FicheLanguages {
        text: join(|label| label.0.as_str(), " · "),
        full: join(|label| label.1.as_str(), ", "),
    });
    FicheMeta {
        runtime,
        chips,
        poster_chips,
        languages,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn item(value: serde_json::Value) -> MediaItem {
        serde_json::from_value(value).expect("titre")
    }

    fn texts(chips: &[FicheChip]) -> Vec<&str> {
        chips.iter().map(|chip| chip.text.as_str()).collect()
    }

    #[test]
    fn un_film_sd_dit_sa_definition_sur_la_ligne_pas_sur_l_affiche() {
        let film = item(
            json!({ "Id": "f", "Name": "F", "Type": "Movie", "RunTimeTicks": 600_000_000_i64,
            "MediaSources": [{ "MediaStreams": [
                { "Type": "Video", "Width": 640, "Height": 480 },
                { "Type": "Audio", "Language": "eng", "IsDefault": true, "Channels": 2 },
            ] }] }),
        );
        let meta = fiche_meta(&film);
        assert_eq!(meta.runtime.as_deref(), Some("1min"));
        assert_eq!(texts(&meta.chips), ["SD"]);
        assert!(meta.poster_chips.is_empty());
        let languages = meta.languages.expect("langues");
        assert_eq!((languages.text.as_str(), languages.full.as_str()), ("EN", "Anglais"));
    }

    #[test]
    fn la_ligne_dans_l_ordre_definition_plage_atmos_canal() {
        let film = item(
            json!({ "Id": "f", "Name": "F", "Type": "Movie", "RunTimeTicks": 39_000_000_000_i64,
            "MediaSources": [{ "MediaStreams": [
                { "Type": "Video", "Width": 3840, "Height": 2160, "VideoRangeType": "DOVIWithHDR10" },
                { "Type": "Audio", "Language": "fre", "IsDefault": true, "Channels": 8, "DisplayTitle": "TrueHD Atmos 7.1" },
                { "Type": "Audio", "Language": "eng", "Channels": 6 },
                { "Type": "Audio", "Language": "jpn" },
                { "Type": "Audio", "Language": "ger" },
            ] }] }),
        );
        let meta = fiche_meta(&film);
        assert_eq!(meta.runtime.as_deref(), Some("1h 05min"));
        assert_eq!(texts(&meta.chips), ["4K", "Vision", "Atmos", "7.1"]);
        assert!(meta.chips[0].accent);
        assert_eq!(meta.chips[1].title.as_deref(), Some("Dolby Vision"));
        assert_eq!(texts(&meta.poster_chips), ["4K", "Vision", "Atmos"]);
        assert_eq!(meta.languages.expect("langues").text, "VF · EN · JP");
    }

    #[test]
    fn sans_flux_ni_puce_ni_langue_et_une_collection_n_a_pas_de_duree() {
        let series = item(json!({ "Id": "s", "Name": "S", "Type": "Series", "RunTimeTicks": 27_000_000_000_i64 }));
        let meta = fiche_meta(&series);
        assert_eq!(meta.runtime.as_deref(), Some("45min"));
        assert!(meta.chips.is_empty() && meta.poster_chips.is_empty() && meta.languages.is_none());
        let set = item(json!({ "Id": "b", "Name": "B", "Type": "BoxSet", "RunTimeTicks": 27_000_000_000_i64 }));
        assert_eq!(fiche_meta(&set).runtime, None);
    }
}

#[cfg(test)]
mod backdrop_tests {
    use serde_json::json;

    use crate::jellyfin::models::MediaItem;
    use crate::library::detail::view_images::fiche_backdrop;

    fn item(value: serde_json::Value) -> MediaItem {
        serde_json::from_value(value).expect("titre")
    }

    #[test]
    fn le_decor_de_la_fiche_suit_le_web() {
        // Un film : son propre décor.
        let film = item(json!({ "Id": "f", "Name": "F", "Type": "Movie", "BackdropImageTags": ["b1"] }));
        assert_eq!(fiche_backdrop(&film), Some(("f".into(), Some("b1".into()))));
        // Un épisode : le décor de sa SÉRIE, jamais sa vignette.
        let episode = item(json!({ "Id": "e", "Name": "E", "Type": "Episode", "SeriesId": "s",
            "ImageTags": { "Primary": "p" }, "ParentBackdropItemId": "s", "ParentBackdropImageTags": ["sb"] }));
        assert_eq!(fiche_backdrop(&episode), Some(("s".into(), Some("sb".into()))));
        // Une saison sans décor à elle : le sien, que Jellyfin sert depuis sa série.
        let season = item(
            json!({ "Id": "sa", "Name": "S1", "Type": "Season", "ParentBackdropItemId": "s",
            "ParentBackdropImageTags": ["sb"] }),
        );
        assert_eq!(fiche_backdrop(&season), Some(("sa".into(), Some("sb".into()))));
        // Sans aucun décor : rien (la scène montre son repli), même avec une affiche.
        let bare = item(json!({ "Id": "c", "Name": "C", "Type": "BoxSet", "ImageTags": { "Primary": "p" } }));
        assert_eq!(fiche_backdrop(&bare), None);
    }
}
