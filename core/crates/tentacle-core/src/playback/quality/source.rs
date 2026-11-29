//! Ce que les règles de la qualité et des URL LISENT d'une fiche Jellyfin :
//! les seuls champs dont elles se servent, aux noms de Jellyfin. Le reste de
//! la fiche (`types/media.ts`) appartient à d'autres règles.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// `VideoRangeType` : Jellyfin la sérialise en CHAÎNE sur certains points
/// d'entrée et en ENTIER (index d'énumération) sur d'autres.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(untagged)]
#[ts(export)]
pub enum QualityVideoRange {
    Text(String),
    Index(f64),
}

/// Une piste d'un fichier (`MediaStream`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "PascalCase", default)]
#[ts(export, optional_fields = nullable)]
pub struct QualityMediaStream {
    /// `Video`, `Audio` ou `Subtitle`.
    #[serde(rename = "Type")]
    pub kind: Option<String>,
    pub codec: Option<String>,
    pub is_default: Option<bool>,
    pub index: Option<f64>,
    pub width: Option<f64>,
    pub height: Option<f64>,
    /// ⚠️ `BitRate` sur une piste, `Bitrate` sur une source : l'API de Jellyfin est ainsi.
    pub bit_rate: Option<f64>,
    pub channels: Option<f64>,
    /// Plage dynamique (`SDR`, `HDR10`, `DOVIWithHDR10`…) — ou son index.
    pub video_range_type: Option<QualityVideoRange>,
    pub hdr10_plus_present_flag: Option<bool>,
    pub dv_profile: Option<f64>,
    pub display_title: Option<String>,
    pub real_frame_rate: Option<f64>,
    pub average_frame_rate: Option<f64>,
}

impl QualityMediaStream {
    /// `stream.Type === kind`.
    pub fn is_kind(&self, kind: &str) -> bool {
        self.kind.as_deref() == Some(kind)
    }

    /// La plage quand elle est du TEXTE ; un entier vaut « inconnu » : on ne
    /// devine pas l'index d'énumération.
    pub fn range_text(&self) -> Option<&str> {
        match &self.video_range_type {
            Some(QualityVideoRange::Text(text)) => Some(text),
            _ => None,
        }
    }
}

/// `TranscodeReasons` : un tableau depuis Jellyfin 10.9, une chaîne à virgules avant.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(untagged)]
#[ts(export)]
pub enum QualityTranscodeReasons {
    List(Vec<String>),
    Text(String),
}

/// Un fichier d'un titre (`MediaSource`), tel que la fiche ou `PlaybackInfo` le rend.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "PascalCase", default)]
#[ts(export, optional_fields = nullable)]
pub struct QualityMediaSource {
    /// Débit total du conteneur.
    pub bitrate: Option<f64>,
    pub media_streams: Option<Vec<QualityMediaStream>>,
    pub default_audio_stream_index: Option<f64>,
    pub transcoding_url: Option<String>,
    pub transcode_reasons: Option<QualityTranscodeReasons>,
}

impl QualityMediaSource {
    /// `source.MediaStreams?.find((s) => s.Type === "Video")`.
    pub fn video(&self) -> Option<&QualityMediaStream> {
        self.media_streams
            .as_deref()?
            .iter()
            .find(|stream| stream.is_kind("Video"))
    }
}

/// Un titre : seule sa liste de fichiers est lue (le premier fait foi).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "PascalCase", default)]
#[ts(export, optional_fields = nullable)]
pub struct QualityMediaItem {
    pub media_sources: Option<Vec<QualityMediaSource>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_range_sent_as_an_integer_is_unknown_and_absent_fields_are_none() {
        let stream: QualityMediaStream =
            serde_json::from_str(r#"{"Type":"Video","VideoRangeType":7,"BitRate":null,"Height":1080}"#).unwrap();
        assert_eq!(stream.video_range_type, Some(QualityVideoRange::Index(7.0)));
        assert_eq!(stream.range_text(), None);
        assert_eq!(stream.bit_rate, None);
        assert_eq!(stream.height, Some(1080.0));
        assert!(stream.is_kind("Video"));
        let text: QualityMediaStream = serde_json::from_str(r#"{"VideoRangeType":"DOVIWithHDR10"}"#).unwrap();
        assert_eq!(text.range_text(), Some("DOVIWithHDR10"));
        assert!(!text.is_kind("Video"));
    }

    #[test]
    fn transcode_reasons_come_as_a_list_or_as_text() {
        let source: QualityMediaSource = serde_json::from_str(r#"{"TranscodeReasons":["A","B"],"Bitrate":5}"#).unwrap();
        assert_eq!(
            source.transcode_reasons,
            Some(QualityTranscodeReasons::List(vec!["A".to_owned(), "B".to_owned()]))
        );
        let old: QualityMediaSource = serde_json::from_str(r#"{"TranscodeReasons":"A, B"}"#).unwrap();
        assert_eq!(
            old.transcode_reasons,
            Some(QualityTranscodeReasons::Text("A, B".to_owned()))
        );
        assert!(old.video().is_none());
    }
}
