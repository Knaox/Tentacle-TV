//! L'échelle de qualité calculée d'après la source, et le plafond « Auto ».
//!
//! Portage à l'identique de `utils/qualityLadder.ts` (shared). Les défauts
//! qu'elle corrige : la liste fixe proposait un « 1080p 30 Mb/s » sur une
//! source 1080p à 12 Mb/s (plus lourd que l'original, pour moins bien) ; le
//! palier « adaptatif » à 70 % du débit donnait à un 1080p HEVC à 2 Mb/s un
//! « 1080p » à 1,5 Mb/s que Jellyfin servait en 540p, en blocs à la première
//! scène d'action (banc du 03/10).
//!
//! La règle : un palier n'existe que s'il ALLÈGE vraiment le flux (au plus
//! 80 % du débit de la source) sans descendre sous le plancher de sa
//! définition (`TRANSCODE_TIERS`). Son débit vidéo est le plus bas de trois
//! valeurs : sa cible, ce que vaut la source en H.264, et ce budget
//! d'allègement. « Originale » reste en tête, sans plafond.

use super::js_math::{js_min, positive};
use super::media_quality::{ORIGINAL_PRESET, QualityPreset, quality_presets, tier_preset};
use super::source::QualityMediaSource;
use crate::playback::plan::{TRANSCODE_TIERS, codec_efficiency, frame_rate_factor, reserved_audio_bitrate};

/// Un palier doit alléger le flux d'au moins 20 % — sinon « Originale » fait mieux, et plus léger.
pub const RELIEF_SHARE: f64 = 0.8;

/// Pas d'arrondi des débits proposés : lisibles au menu, jamais arrondis vers le haut.
const ROUNDING: f64 = 100_000.0;

/// Ce que l'échelle lit de la source.
struct SourceFacts<'a> {
    /// Débit total du conteneur — ce que le réseau porte réellement.
    total: Option<f64>,
    /// Débit de la piste vidéo ; le total quand Jellyfin ne le donne pas (estimation haute).
    video: Option<f64>,
    codec: Option<&'a str>,
    height: Option<f64>,
    fps: Option<f64>,
}

/// ⚠️ La casse diffère entre les deux débits : `MediaSource.Bitrate` et
/// `MediaStream.BitRate`, c'est l'API de Jellyfin qui est ainsi.
fn read_source(source: Option<&QualityMediaSource>) -> SourceFacts<'_> {
    let video = source.and_then(QualityMediaSource::video);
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

/// La liste des qualités proposables pour une source.
///
/// Débit inconnu : la liste de repli — mieux vaut un barème approximatif
/// qu'un sélecteur vide. Une source déjà plus légère que tout palier sain n'a
/// que « Originale » : il n'y a rien à alléger.
pub fn build_quality_ladder(source: Option<&QualityMediaSource>) -> Vec<QualityPreset> {
    let facts = read_source(source);
    let Some(total) = facts.total else {
        return quality_presets();
    };
    let boost = frame_rate_factor(facts.fps);
    let source_as_h264 = facts.video.unwrap_or(total) / codec_efficiency(facts.codec);
    let mut ladder = vec![ORIGINAL_PRESET];
    for tier in &TRANSCODE_TIERS {
        // Jamais plus de pixels que la source : aucun 1080p sur une source 720p.
        if facts.height.is_some_and(|height| tier.height > height) {
            continue;
        }
        let audio = reserved_audio_bitrate(Some(tier.height));
        let wanted = js_min(
            js_min(tier.nominal * boost, source_as_h264),
            total * RELIEF_SHARE - audio,
        );
        let video = (wanted / ROUNDING).floor() * ROUNDING;
        if video < tier.floor * boost {
            continue;
        }
        // Des débits strictement décroissants : un palier qui ne coûte pas
        // moins que le précédent n'a aucun sens dans un menu fait pour alléger.
        let previous = ladder.last().filter(|_| ladder.len() > 1);
        if previous.is_some_and(|previous| video + audio >= previous.bitrate.unwrap_or(0.0)) {
            continue;
        }
        if let Some(preset) = tier_preset(tier, video + audio) {
            ladder.push(preset);
        }
    }
    ladder
}

/// Le palier d'une clé DANS une échelle donnée. Retombe sur « Originale »
/// quand la clé n'y figure pas — le garde-fou du changement de média : un
/// palier proposé sur un fichier peut ne plus l'être sur le suivant, et il ne
/// doit jamais rester une clé fantôme. `key` est un texte : un réglage d'avant
/// peut porter une clé qui n'existe plus.
pub fn find_preset(key: &str, ladder: &[QualityPreset]) -> QualityPreset {
    ladder
        .iter()
        .find(|preset| preset.key.as_str() == key)
        .or(ladder.first())
        .copied()
        .unwrap_or(ORIGINAL_PRESET)
}

/// Vrai si la clé courante est encore proposée par l'échelle.
pub fn is_preset_offered(key: &str, ladder: &[QualityPreset]) -> bool {
    ladder.iter().any(|preset| preset.key.as_str() == key)
}

/// Le plafond ne se déclenche que si le débit mesuré ne couvre pas la source
/// × 1,2 : en deçà de cette marge la lecture directe tiendrait sans doute,
/// mais calerait au premier pic du fichier.
pub const TRIGGER_MARGIN: f64 = 1.2;

/// Part du débit mesuré qu'un palier peut consommer : viser 100 % ne laisse
/// aucune place aux pics d'encodage ni au reste du trafic du téléviseur.
pub const APPLY_MARGIN: f64 = 0.8;

/// La plus haute définition de l'échelle qu'un BUDGET (débit total, audio
/// compris) porte au-dessus de son plancher, avec tout ce budget : le débit
/// s'adapte à l'intérieur d'une définition, il ne saute pas d'un palier fixe
/// au suivant. `None` : aucun palier ne tient dans ce budget.
pub fn best_tier_for_budget(source: Option<&QualityMediaSource>, budget_bps: f64) -> Option<QualityPreset> {
    let boost = frame_rate_factor(read_source(source).fps);
    for preset in build_quality_ladder(source) {
        let Some(bitrate) = preset.bitrate else {
            continue;
        };
        let floor = TRANSCODE_TIERS
            .iter()
            .find(|tier| tier.key == preset.key.as_str())
            .map_or(0.0, |tier| tier.floor)
            * boost;
        let audio = reserved_audio_bitrate(preset.height);
        let video = ((js_min(bitrate, budget_bps) - audio) / ROUNDING).floor() * ROUNDING;
        if video >= floor {
            return Some(QualityPreset {
                bitrate: Some(video + audio),
                ..preset
            });
        }
    }
    None
}

/// Le palier à imposer quand la connexion MESURÉE ne porte pas le fichier.
///
/// `None` = aucun plafond : mesure absente (échec, serveur sans BitrateTest),
/// débit source inconnu, connexion assez large (≥ source × `TRIGGER_MARGIN`),
/// ou aucun palier plus léger que la source. Sinon, le meilleur palier pour
/// mesure × `APPLY_MARGIN` — et si rien ne tient, le palier le plus bas :
/// mieux vaut une image modeste qu'un lecteur qui charge.
pub fn cap_for_bitrate(source: Option<&QualityMediaSource>, measured_bps: Option<f64>) -> Option<QualityPreset> {
    let measured = measured_bps?;
    let total = read_source(source).total?;
    if measured >= total * TRIGGER_MARGIN {
        return None;
    }
    let ladder = build_quality_ladder(source);
    let lowest = ladder.iter().rev().find(|preset| preset.bitrate.is_some()).copied()?;
    best_tier_for_budget(source, measured * APPLY_MARGIN).or(Some(lowest))
}
