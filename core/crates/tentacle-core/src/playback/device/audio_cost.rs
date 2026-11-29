//! Ce que COÛTE un son décodé par l'appareil (extension FFmpeg du lecteur),
//! en millièmes d'un cœur de box — Cortex-A53 à 1,6 GHz (box net+, BCM7271).
//!
//! Portage à l'identique de `audioDecodeCost.ts` (shared). Mesuré le 07/10
//! (`ffmpeg -threads 1 -benchmark`, le même libavcodec que l'extension, un
//! cœur d'Apple M4, 60 s de bruit rose), en ms de processeur par seconde de
//! son : AAC 2.0 1,05 · E-AC3 5.1 1,33 · AC3 5.1 1,65 · DTS (cœur) 5.1 3,37 ·
//! TrueHD 5.1 11,2 à 15,4.
//!
//! Le TrueHD coûte le MÊME prix quel que soit son débit : c'est la
//! reconstruction des échantillons, par canal et par seconde, qui pèse — d'où
//! un coût par canal-échantillon, pas par débit. Un cœur d'A53 à 1,6 GHz est
//! ~12 fois plus lent qu'un cœur de M4 (hypothèse à relever sur la vraie box).
//! Le DTS-HD MA ne se fabrique pas avec les outils libres : compté comme le
//! TrueHD (même famille sans perte), à relever.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::js_match::{contains_ignore_ascii_case, contains_word_ignore_ascii_case};
use crate::playback::js_number::{js_round, js_truthy};

/// Facteur cœur M4 → cœur Cortex-A53 à 1,6 GHz.
pub const A53_SLOWDOWN: f64 = 12.0;

/// Un codec inconnu : compté comme le plus cher des sons à perte (prudence).
const UNKNOWN_M4_COST: f64 = 3.37;

/// La piste son, telle que la fiche la décrit (champs de Jellyfin,
/// `MediaStream` de `types/media.ts` : seuls les champs lus par les règles de
/// l'appareil — coût du décodage et verdict).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "PascalCase", default)]
#[ts(export, optional_fields = nullable)]
pub struct DeviceAudioSource {
    pub codec: Option<String>,
    pub profile: Option<String>,
    pub channels: Option<f64>,
    pub sample_rate: Option<f64>,
    pub display_title: Option<String>,
}

impl DeviceAudioSource {
    /// `` `${Profile ?? ""} ${DisplayTitle ?? ""}` `` : ce qui nomme la variante du son.
    pub(super) fn label(&self) -> String {
        format!(
            "{} {}",
            self.profile.as_deref().unwrap_or_default(),
            self.display_title.as_deref().unwrap_or_default()
        )
    }
}

/// Le coût mesuré d'une seconde de son, sur un cœur de M4, pour 6 canaux à 48 kHz (ms/s).
fn m4_cost_6ch_48k(codec: &str) -> f64 {
    match codec {
        "aac" => 1.05 * 3.0, // mesuré en stéréo : ramené à 6 canaux
        "ac3" => 1.65,
        "eac3" => 1.33,
        "dts" => 3.37,
        "truehd" | "dtshd" => 13.0,
        "flac" | "opus" | "vorbis" => 2.0,
        "mp3" => 1.0,
        // La table d'origine est un objet JavaScript : ces deux noms y trouvent
        // un membre hérité (ni nombre, ni absent), et le calcul rend NaN.
        "constructor" | "__proto__" => f64::NAN,
        _ => UNKNOWN_M4_COST,
    }
}

/// `/dts-hd ma|dts-hd master|\bma\b|dts:x|dts-x|\bxll\b/i`.
fn dts_hd_lossless(label: &str) -> bool {
    ["dts-hd ma", "dts-hd master", "dts:x", "dts-x"]
        .into_iter()
        .any(|name| contains_ignore_ascii_case(label, name))
        || contains_word_ignore_ascii_case(label, "ma")
        || contains_word_ignore_ascii_case(label, "xll")
}

/// La famille de coût : `dtshd` pour un DTS-HD MA / DTS:X (sans perte), sinon le codec de Jellyfin.
pub fn audio_cost_codec(audio: &DeviceAudioSource) -> String {
    let codec = audio.codec.as_deref().unwrap_or_default().to_lowercase();
    if codec == "dca" || codec.starts_with("dts") {
        let family = if dts_hd_lossless(&audio.label()) {
            "dtshd"
        } else {
            "dts"
        };
        return family.to_owned();
    }
    match codec.as_str() {
        "mlp" => "truehd".to_owned(),
        "e-ac-3" | "ec-3" => "eac3".to_owned(),
        _ => codec,
    }
}

/// Le coût estimé du décodage de ce son sur un cœur d'A53, en millièmes de
/// cœur (100 = 10 % d'un cœur). Proportionnel aux canaux et à la fréquence.
pub fn audio_decode_cost_per_mille(audio: &DeviceAudioSource) -> f64 {
    let positive = |value: Option<f64>, fallback: f64| match value {
        Some(known) if js_truthy(known) && known > 0.0 => known,
        _ => fallback,
    };
    let base = m4_cost_6ch_48k(&audio_cost_codec(audio));
    let channels = positive(audio.channels, 6.0);
    let rate = positive(audio.sample_rate, 48_000.0);
    js_round(base * (channels / 6.0) * (rate / 48_000.0) * A53_SLOWDOWN)
}
