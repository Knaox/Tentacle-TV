//! La SONDE d'un navigateur : les questions sont posées ICI (types MIME, voie),
//! le navigateur ne fait qu'y répondre (`PlayerFactory::probe` de l'interface
//! Dioxus). Les réponses deviennent les capacités du profil.
//!
//! Portage à l'identique de `apps/web/src/lib/deviceProfile/codecs.ts`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Par où le navigateur répond.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum BrowserProbeVia {
    /// `HTMLMediaElement.canPlayType(mime) !== ""` — la lecture directe.
    NativeElement,
    /// `MediaSource.isTypeSupported(mime)` s'il existe, sinon `canPlayType`
    /// — le chemin d'hls.js.
    MediaSourceOrNative,
}

/// Une question posée au navigateur.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct BrowserProbeQuestion {
    pub via: BrowserProbeVia,
    pub mime: String,
}

/// Les réponses du navigateur, dans l'ordre des questions, et son agent.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct BrowserProbeAnswers {
    pub answers: Vec<bool>,
    #[serde(default)]
    #[ts(optional = nullable)]
    pub user_agent: Option<String>,
}

const NATIVE: BrowserProbeVia = BrowserProbeVia::NativeElement;
const MSE: BrowserProbeVia = BrowserProbeVia::MediaSourceOrNative;

/// Toutes les questions, une fois chacune (l'ordre fait foi pour les réponses).
const QUESTIONS: &[(BrowserProbeVia, &str)] = &[
    (NATIVE, r#"video/mp4; codecs="avc1.640029""#),
    (NATIVE, r#"video/mp4; codecs="hvc1.1.6.L120.B0""#),
    (NATIVE, r#"video/mp4; codecs="hev1.1.6.L120.B0""#),
    (NATIVE, r#"video/webm; codecs="vp9""#),
    (NATIVE, r#"video/webm; codecs="vp09.00.51.08""#),
    (NATIVE, r#"video/mp4; codecs="av01.0.15M.10""#),
    (NATIVE, r#"audio/mp4; codecs="mp4a.40.2""#),
    (NATIVE, r#"audio/mp4; codecs="mp4a.69""#),
    (NATIVE, r#"audio/mp4; codecs="mp4a.6B""#),
    (NATIVE, r#"audio/mp4; codecs="ac-3""#),
    (NATIVE, r#"audio/mp4; codecs="ec-3""#),
    (NATIVE, r#"audio/mp4; codecs="flac""#),
    (NATIVE, r#"audio/mp4; codecs="opus""#),
    (NATIVE, r#"video/mp4; codecs="hvc1.2.4.L120.B0""#),
    (NATIVE, r#"video/mp4; codecs="hev1.2.4.L120.B0""#),
    (NATIVE, "video/webm"),
    (MSE, r#"video/mp4; codecs="avc1.640029""#),
    (MSE, r#"video/mp4; codecs="hev1.1.6.L150.B0""#),
    (MSE, r#"video/mp4; codecs="hvc1.1.6.L150.B0""#),
    (MSE, r#"video/webm; codecs="vp09.00.51.08""#),
    (MSE, r#"video/mp4; codecs="vp09.00.51.08""#),
    (MSE, r#"video/mp4; codecs="av01.0.15M.10""#),
    (MSE, r#"video/mp4; codecs="av01.0.08M.08""#),
    (MSE, r#"audio/mp4; codecs="mp4a.40.2""#),
    (MSE, r#"audio/mp4; codecs="mp4a.69""#),
    (MSE, r#"audio/mp4; codecs="mp4a.6B""#),
    (MSE, r#"audio/mp4; codecs="ac-3""#),
    (MSE, r#"audio/mp4; codecs="ec-3""#),
    (MSE, r#"audio/mp4; codecs="flac""#),
    (MSE, r#"audio/mp4; codecs="opus""#),
    (MSE, r#"video/mp4; codecs="hvc1.2.4.L120.B0""#),
    (MSE, r#"video/mp4; codecs="hev1.2.4.L120.B0""#),
];

/// Les questions à poser au navigateur.
pub fn browser_probe_questions() -> Vec<BrowserProbeQuestion> {
    QUESTIONS
        .iter()
        .map(|(via, mime)| BrowserProbeQuestion {
            via: *via,
            mime: (*mime).to_owned(),
        })
        .collect()
}

/// Ce que le navigateur sait, tiré de ses réponses. `native_*` : `<video src>`
/// (lecture directe) ; `can_*` : MSE (hls.js).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BrowserCaps {
    pub native_h264: bool,
    pub native_hevc: bool,
    pub native_vp9: bool,
    pub native_av1: bool,
    pub native_aac: bool,
    pub native_mp3: bool,
    pub native_ac3: bool,
    pub native_eac3: bool,
    pub native_flac: bool,
    pub native_opus: bool,
    pub can_h264: bool,
    pub can_hevc: bool,
    pub can_vp9: bool,
    pub can_av1: bool,
    pub can_av1_sdr: bool,
    pub can_aac: bool,
    pub can_mp3: bool,
    pub can_ac3: bool,
    pub can_eac3: bool,
    pub can_flac: bool,
    pub can_opus: bool,
    pub hevc_main10: bool,
    pub webm_container: bool,
    pub chromium: bool,
    pub av_foundation: bool,
}

impl BrowserCaps {
    /// Les capacités d'après les réponses ; une réponse manquante vaut « non ».
    pub fn from_answers(answers: &BrowserProbeAnswers) -> Self {
        let ask = |via: BrowserProbeVia, mime: &str| {
            QUESTIONS
                .iter()
                .position(|(question_via, question_mime)| *question_via == via && *question_mime == mime)
                .and_then(|index| answers.answers.get(index).copied())
                .unwrap_or(false)
        };
        let native = |codec: &str, container: &str| ask(NATIVE, &format!(r#"video/{container}; codecs="{codec}""#));
        let native_audio = |codec: &str| ask(NATIVE, &format!(r#"audio/mp4; codecs="{codec}""#));
        let video = |codec: &str, container: &str| ask(MSE, &format!(r#"video/{container}; codecs="{codec}""#));
        let audio = |codec: &str| ask(MSE, &format!(r#"audio/mp4; codecs="{codec}""#));
        let can_vp9 = video("vp09.00.51.08", "webm") || video("vp09.00.51.08", "mp4");
        let agent = answers.user_agent.as_deref().unwrap_or("");
        let chrome = agent.contains("Chrome/") || agent.contains("Chromium/");
        Self {
            native_h264: native("avc1.640029", "mp4"),
            native_hevc: native("hvc1.1.6.L120.B0", "mp4") || native("hev1.1.6.L120.B0", "mp4"),
            native_vp9: native("vp9", "webm") || native("vp09.00.51.08", "webm"),
            native_av1: native("av01.0.15M.10", "mp4"),
            native_aac: native_audio("mp4a.40.2"),
            native_mp3: native_audio("mp4a.69") || native_audio("mp4a.6B"),
            native_ac3: native_audio("ac-3"),
            native_eac3: native_audio("ec-3"),
            native_flac: native_audio("flac"),
            native_opus: native_audio("opus"),
            can_h264: video("avc1.640029", "mp4"),
            can_hevc: video("hev1.1.6.L150.B0", "mp4") || video("hvc1.1.6.L150.B0", "mp4"),
            can_vp9,
            can_av1: video("av01.0.15M.10", "mp4"),
            can_av1_sdr: video("av01.0.08M.08", "mp4"),
            can_aac: audio("mp4a.40.2"),
            can_mp3: audio("mp4a.69") || audio("mp4a.6B"),
            can_ac3: audio("ac-3"),
            can_eac3: audio("ec-3"),
            can_flac: audio("flac"),
            can_opus: audio("opus"),
            hevc_main10: video("hvc1.2.4.L120.B0", "mp4")
                || video("hev1.2.4.L120.B0", "mp4")
                || native("hvc1.2.4.L120.B0", "mp4")
                || native("hev1.2.4.L120.B0", "mp4"),
            webm_container: ask(NATIVE, "video/webm"),
            chromium: chrome && can_vp9,
            av_foundation: !chrome && !agent.contains("Android") && agent.contains("AppleWebKit/"),
        }
    }

    /// Les plages dynamiques que le navigateur affiche (`supportedDynamicRanges`).
    pub fn dynamic_ranges(&self) -> Vec<String> {
        let mut ranges = vec!["Unknown", "SDR"];
        if self.hevc_main10 {
            ranges.extend([
                "HDR10",
                "HDR10Plus",
                "HLG",
                "DOVIWithHDR10",
                "DOVIWithHDR10Plus",
                "DOVIWithHLG",
                "DOVIWithSDR",
            ]);
        }
        ranges.into_iter().map(str::to_owned).collect()
    }
}
