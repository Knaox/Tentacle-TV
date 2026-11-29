//! Quelles variantes proposer pour GARDER un titre hors ligne, sur cette
//! plateforme, pour ce fichier — logique pure.
//!
//! Portage à l'identique de `variants/offlineVariants.ts` (offline-core).
//! Hors ligne, personne ne transcode : le fichier doit se lire tel quel.
//! Depuis que le mobile embarque le lecteur avancé (libmpv), l'appareil lit
//! presque tout : l'original est la carte normale. L'Allégé (recompressé par
//! le serveur) reste offert à côté.
//!
//! La variante `remux` (« qualité d'origine en MP4 », palier `pmax`) n'est
//! plus proposée ; le type et `REMUX_PRESET` restent : les titres déjà gardés
//! sous cette forme se lisent et s'affichent encore.
//!
//! Deux cartes possibles, dans cet ordre : `original`, `light`. Ce qui est
//! exclu l'est avec sa raison : le dialogue peut l'expliquer.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::platform_support::OfflinePlatformMediaSupport;
use crate::offline::rules::js_json::JsValue;
use crate::offline::rules::sync::OfflineDownloadCapabilities;
use crate::text::js_trim;

/// Le palier « qualité d'origine en MP4 » côté serveur — lu, plus jamais écrit.
pub const REMUX_PRESET: &str = "pmax";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum OfflineVariantKind {
    Original,
    Remux,
    Light,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum OfflineVariantReason {
    /// Original : lisible tel quel.
    Playable,
    /// Allégé : toujours disponible avec le droit de conversion.
    Fallback,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum OfflineExclusionReason {
    Container,
    VideoCodec,
    AudioCodec,
    DolbyVision,
    Interlaced,
    Right,
}

/// Pistes audio de la source lisibles / non lisibles ici (index Jellyfin).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OfflineVariantAudio {
    pub playable: Vec<Option<f64>>,
    pub unplayable: Vec<Option<f64>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineVariantCard {
    pub kind: OfflineVariantKind,
    pub reason: OfflineVariantReason,
    pub audio: OfflineVariantAudio,
    /// Exacte (original), `null` pour l'Allégé.
    pub size_bytes: Option<f64>,
    pub size_is_estimate: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OfflineVariantExclusion {
    pub kind: OfflineVariantKind,
    pub reason: OfflineExclusionReason,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OfflineVariantPlan {
    pub cards: Vec<OfflineVariantCard>,
    pub excluded: Vec<OfflineVariantExclusion>,
}

/// Une piste de la source, réduite à ce que la décision lit (champs de Jellyfin).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "PascalCase", default)]
#[ts(export, optional_fields = nullable)]
pub struct OfflineVariantStream {
    pub r#type: Option<String>,
    pub codec: Option<String>,
    pub index: Option<f64>,
    /// Le profil Dolby Vision (5, 7, 8…).
    #[ts(type = "number")]
    pub dv_profile: Option<JsValue>,
    /// ⚠️ Jellyfin la sérialise en CHAÎNE ou en ENTIER selon le point d'entrée.
    #[ts(type = "string | number")]
    pub video_range_type: Option<JsValue>,
    pub is_interlaced: Option<bool>,
}

/// La source d'un titre (`MediaSources[0]`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "PascalCase", default)]
#[ts(export, optional_fields = nullable)]
pub struct OfflineVariantSource {
    pub container: Option<String>,
    #[ts(type = "number")]
    pub size: Option<JsValue>,
    pub media_streams: Option<Vec<OfflineVariantStream>>,
}

/// Le titre, réduit à ses sources (`MediaItem`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "PascalCase", default)]
#[ts(export, optional_fields = nullable)]
pub struct OfflineVariantItem {
    pub media_sources: Option<Vec<OfflineVariantSource>>,
}

/// Même découpe que `containerExt` du dialogue : premier jeton, repli `mkv`.
fn first_container(container: Option<&str>) -> String {
    let first = js_trim(container.unwrap_or("").split(',').next().unwrap_or("")).to_lowercase();
    let plain = (1..=5).contains(&first.len())
        && first
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit());
    if plain { first } else { "mkv".to_owned() }
}

fn codec_of(stream: Option<&OfflineVariantStream>) -> String {
    let codec = stream
        .and_then(|stream| stream.codec.as_deref())
        .unwrap_or("")
        .to_lowercase();
    if codec == "h265" { "hevc".to_owned() } else { codec }
}

/// Dolby Vision qu'aucun des deux lecteurs ne rend correctement : le profil 5
/// (couche de base IPT, couleurs fausses) et le profil 7 (double couche). Un
/// `VideoRangeType` textuel « DOVI » sans profil connu est traité de même,
/// par prudence. Les profils 8 (base HDR10/HLG/SDR) et 4 passent.
fn incompatible_dolby_vision(video: &OfflineVariantStream) -> bool {
    if let Some(profile) = &video.dv_profile {
        return matches!(profile.as_number(), Some(number) if number == 5.0 || number == 7.0);
    }
    let range = video
        .video_range_type
        .as_ref()
        .and_then(JsValue::as_str)
        .unwrap_or("")
        .to_uppercase();
    range.contains("DOVI") || range.contains("DOLBY")
}

pub fn offline_variants_for(
    item: &OfflineVariantItem,
    platform: &OfflinePlatformMediaSupport,
    capabilities: &OfflineDownloadCapabilities,
) -> OfflineVariantPlan {
    let mut plan = OfflineVariantPlan::default();
    // Invisibilité stricte : sans droit, pas même une raison.
    if !capabilities.downloads {
        return plan;
    }
    let source = item.media_sources.as_ref().and_then(|sources| sources.first());
    let streams = source.and_then(|source| source.media_streams.as_deref()).unwrap_or(&[]);
    let video = streams.iter().find(|stream| stream.r#type.as_deref() == Some("Video"));
    let audios: Vec<&OfflineVariantStream> = streams
        .iter()
        .filter(|stream| stream.r#type.as_deref() == Some("Audio"))
        .collect();
    let container = first_container(source.and_then(|source| source.container.as_deref()));
    let video_codec = codec_of(video);
    let size = source
        .and_then(|source| source.size.as_ref())
        .and_then(JsValue::as_number)
        .filter(|size| *size > 0.0);
    let readable = |stream: &&OfflineVariantStream| platform.audio_codecs.contains(&codec_of(Some(stream)));
    let audio = OfflineVariantAudio {
        playable: audios
            .iter()
            .filter(|stream| readable(stream))
            .map(|stream| stream.index)
            .collect(),
        unplayable: audios
            .iter()
            .filter(|stream| !readable(stream))
            .map(|stream| stream.index)
            .collect(),
    };
    let dolby_vision = video.is_some_and(incompatible_dolby_vision);
    let interlaced = video.and_then(|video| video.is_interlaced) == Some(true) && !platform.deinterlaces;

    // Original : le fichier tel quel. Plusieurs pistes dont une seule lisible :
    // l'original reste proposé, la carte porte les pistes perdues.
    let original_refusal = if dolby_vision {
        Some(OfflineExclusionReason::DolbyVision)
    } else if interlaced {
        Some(OfflineExclusionReason::Interlaced)
    } else if !platform.containers.contains(&container) {
        Some(OfflineExclusionReason::Container)
    } else if !platform.video_codecs.contains(&video_codec) {
        Some(OfflineExclusionReason::VideoCodec)
    } else if !audios.is_empty() && audio.playable.is_empty() {
        Some(OfflineExclusionReason::AudioCodec)
    } else {
        None
    };
    let mut settle = |kind, refusal: Option<OfflineExclusionReason>, reason, size_bytes, size_is_estimate| match refusal
    {
        Some(reason) => plan.excluded.push(OfflineVariantExclusion { kind, reason }),
        None => plan.cards.push(OfflineVariantCard {
            kind,
            reason,
            audio: audio.clone(),
            size_bytes,
            size_is_estimate,
        }),
    };
    settle(
        OfflineVariantKind::Original,
        original_refusal,
        OfflineVariantReason::Playable,
        size,
        false,
    );
    // Allégé : le repli, dès que la conversion est permise. Il vient APRÈS
    // l'original, donc il n'est jamais le défaut — mais il reste offert à côté.
    let light_refusal = (!capabilities.light_downloads).then_some(OfflineExclusionReason::Right);
    settle(
        OfflineVariantKind::Light,
        light_refusal,
        OfflineVariantReason::Fallback,
        None,
        true,
    );
    plan
}
