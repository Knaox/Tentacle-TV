//! L'échelle de qualité d'une source — la part STRICTEMENT nécessaire au
//! palier qu'impose un plafond de débit (`rights_cap_tier`).
//!
//! Portage à l'identique de `buildQualityLadder` et `bestTierForBudget`
//! (`utils/qualityLadder.ts`, shared) et de `QUALITY_PRESETS`
//! (`utils/mediaQuality.ts`). Ces règles appartiennent au sujet « qualité »
//! (`playback::quality`) : recopiées ici faute de pouvoir l'attendre, privées,
//! à remplacer par les siennes quand elles existent.
//!
//! La règle : un palier n'existe que s'il ALLÈGE vraiment le flux (au plus
//! 80 % du débit de la source) sans descendre sous le plancher de sa
//! définition. Son débit vidéo est le plus bas de trois valeurs : sa cible, ce
//! que vaut la source en H.264, et ce budget d'allègement.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::js_math::{js_min, js_min_of};
use super::rights::RightsSource;
use crate::playback::js_number::js_truthy;
use crate::playback::plan::{TRANSCODE_TIERS, codec_efficiency, frame_rate_factor, reserved_audio_bitrate};

/// Un palier de qualité (`QualityPreset` d'origine). ⚠️ `key` est une clé
/// i18n (`original`, `quality1080p`…) : elle ne se renomme pas.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RightsQualityPreset {
    pub key: String,
    /// Débit max envoyé au serveur Jellyfin (b/s). `null` : pas de plafond (lecture directe).
    pub bitrate: Option<f64>,
    /// Largeur max (px). `null` : pas de redimensionnement.
    pub width: Option<f64>,
    /// Hauteur max (px). `null` : pas de redimensionnement.
    pub height: Option<f64>,
}

/// Toujours en tête de liste : le fichier tel quel, aucun plafond.
fn original() -> RightsQualityPreset {
    RightsQualityPreset {
        key: "original".to_owned(),
        bitrate: None,
        width: None,
        height: None,
    }
}

/// La liste de REPLI, servie quand le débit de la source est inconnu.
fn quality_presets() -> Vec<RightsQualityPreset> {
    let tiers = TRANSCODE_TIERS
        .iter()
        .filter(|tier| tier.key != "quality1080pHigh")
        .map(|tier| RightsQualityPreset {
            key: tier.key.to_owned(),
            bitrate: Some(tier.nominal + reserved_audio_bitrate(Some(tier.height))),
            width: Some(tier.width),
            height: Some(tier.height),
        });
    std::iter::once(original()).chain(tiers).collect()
}

/// Un palier doit alléger le flux d'au moins 20 % — sinon « Originale » fait mieux, et plus léger.
const RELIEF_SHARE: f64 = 0.8;

/// Pas d'arrondi des débits proposés : lisibles au menu, jamais arrondis vers le haut.
const ROUNDING: f64 = 100_000.0;

struct SourceFacts<'a> {
    /// Débit total du conteneur — ce que le réseau porte réellement.
    total: Option<f64>,
    /// Débit de la piste vidéo ; le total quand Jellyfin ne le donne pas (estimation haute).
    video: Option<f64>,
    codec: Option<&'a str>,
    height: Option<f64>,
    fps: Option<f64>,
}

fn positive(value: Option<f64>) -> Option<f64> {
    value.filter(|value| js_truthy(*value) && *value > 0.0)
}

fn read_source(source: Option<&RightsSource>) -> SourceFacts<'_> {
    let video = RightsSource::video(source);
    let video_bitrate = positive(video.and_then(|video| video.bit_rate));
    let total = positive(source.and_then(|source| source.bitrate)).or(video_bitrate);
    SourceFacts {
        total,
        video: video_bitrate.or(total),
        codec: video.and_then(|video| video.codec.as_deref()),
        height: positive(video.and_then(|video| video.height)),
        fps: positive(video.and_then(|video| video.real_frame_rate))
            .or_else(|| positive(video.and_then(|video| video.average_frame_rate))),
    }
}

/// La liste des qualités proposables pour une source. Débit inconnu : la liste
/// de repli ; une source déjà plus légère que tout palier sain n'a que
/// « Originale ».
pub(super) fn build_quality_ladder(source: Option<&RightsSource>) -> Vec<RightsQualityPreset> {
    let facts = read_source(source);
    let Some(total) = facts.total else {
        return quality_presets();
    };
    let boost = frame_rate_factor(facts.fps);
    let source_as_h264 = facts.video.unwrap_or(total) / codec_efficiency(facts.codec);
    let mut ladder = vec![original()];
    let mut previous: Option<f64> = None;
    for tier in &TRANSCODE_TIERS {
        // Jamais plus de pixels que la source : aucun 1080p sur une source 720p.
        if facts.height.is_some_and(|height| tier.height > height) {
            continue;
        }
        let audio = reserved_audio_bitrate(Some(tier.height));
        let wanted = js_min_of([tier.nominal * boost, source_as_h264, total * RELIEF_SHARE - audio]);
        let video = (wanted / ROUNDING).floor() * ROUNDING;
        // Sous le plancher, ou pas plus léger que le palier précédent : pas proposé.
        if video < tier.floor * boost || previous.is_some_and(|previous| video + audio >= previous) {
            continue;
        }
        previous = Some(video + audio);
        ladder.push(RightsQualityPreset {
            key: tier.key.to_owned(),
            bitrate: Some(video + audio),
            width: Some(tier.width),
            height: Some(tier.height),
        });
    }
    ladder
}

/// La plus haute définition de l'échelle qu'un BUDGET (débit total, audio
/// compris) porte au-dessus de son plancher, avec tout ce budget. `None` :
/// aucun palier ne tient dans ce budget.
pub(super) fn best_tier_for_budget(source: Option<&RightsSource>, budget_bps: f64) -> Option<RightsQualityPreset> {
    let boost = frame_rate_factor(read_source(source).fps);
    build_quality_ladder(source).into_iter().find_map(|preset| {
        let bitrate = preset.bitrate?;
        let floor = TRANSCODE_TIERS
            .iter()
            .find(|tier| tier.key == preset.key)
            .map_or(0.0, |tier| tier.floor)
            * boost;
        let audio = reserved_audio_bitrate(preset.height);
        let video = ((js_min(bitrate, budget_bps) - audio) / ROUNDING).floor() * ROUNDING;
        (video >= floor).then_some(RightsQualityPreset {
            bitrate: Some(video + audio),
            ..preset
        })
    })
}
