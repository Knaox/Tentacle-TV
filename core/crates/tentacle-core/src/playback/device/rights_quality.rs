//! L'échelle de qualité face aux droits de lecture du compte
//! (docs/DROITS-UTILISATEURS.md § 9.2) — la même règle pour le web, le bureau
//! et les téléviseurs :
//!
//! - un palier RÉENCODE l'image : sans ce droit, le menu n'offre que
//!   « Originale » ;
//! - le plafond d'un client distant borne le menu, et impose un palier dès que
//!   la source le dépasse — même en « Originale » choisie à la main : c'est la
//!   règle du serveur, pas une préférence qu'on désarme.
//!
//! Portage à l'identique de `rightsQuality.ts` (shared).

use super::rights::{PlaybackRights, RightsSource};
use super::rights_ladder::{RightsQualityPreset, best_tier_for_budget, build_quality_ladder};
use crate::playback::js_number::js_truthy;

/// Les paliers que le compte peut demander, dans l'ordre reçu.
pub fn offered_quality_presets(presets: &[RightsQualityPreset], rights: &PlaybackRights) -> Vec<RightsQualityPreset> {
    let offered = |preset: &&RightsQualityPreset| match (preset.bitrate, rights.max_bitrate) {
        (None, _) => true,
        (Some(_), _) if !rights.video_transcoding => false,
        (Some(_), None) => true,
        (Some(bitrate), Some(cap)) => bitrate <= cap,
    };
    presets.iter().filter(offered).cloned().collect()
}

/// Le débit total de la source (conteneur, sinon piste vidéo) ; `None` : inconnu.
/// Un débit de conteneur NUL ne passe pas la main à la piste (`??`) : inconnu.
pub fn source_total_bitrate(source: Option<&RightsSource>) -> Option<f64> {
    let total = source
        .and_then(|source| source.bitrate)
        .or_else(|| RightsSource::video(source).and_then(|video| video.bit_rate))?;
    (js_truthy(total) && total > 0.0).then_some(total)
}

/// Le palier qu'impose le plafond de ce client : `None` sans plafond, sans
/// droit de réencoder (la lecture se juge alors à part, `exceeds_bitrate_cap`),
/// ou quand la source tient dessous. Rien ne tient : le palier le plus bas,
/// que le serveur borne de toute façon.
pub fn rights_cap_tier(source: Option<&RightsSource>, rights: &PlaybackRights) -> Option<RightsQualityPreset> {
    let cap = rights.max_bitrate?;
    let total = source_total_bitrate(source)?;
    if !rights.video_transcoding || total <= cap {
        return None;
    }
    best_tier_for_budget(source, cap).or_else(|| {
        build_quality_ladder(source)
            .into_iter()
            .rfind(|preset| preset.bitrate.is_some())
    })
}

/// Le fichier tel quel dépasse le plafond de ce client (le lire exigerait de le réencoder).
pub fn exceeds_bitrate_cap(source: Option<&RightsSource>, rights: &PlaybackRights) -> bool {
    match (rights.max_bitrate, source_total_bitrate(source)) {
        (Some(cap), Some(total)) => total > cap,
        _ => false,
    }
}

/// Le palier le plus léger des deux (`None` : aucun). Un palier sans débit
/// (« Originale ») cède toujours à l'autre.
pub fn lighter_preset(a: Option<&RightsQualityPreset>, b: Option<&RightsQualityPreset>) -> Option<RightsQualityPreset> {
    let Some((a, a_bitrate)) = a.and_then(|a| Some((a, a.bitrate?))) else {
        return b.cloned();
    };
    let Some(b_bitrate) = b.and_then(|b| b.bitrate) else {
        return Some(a.clone());
    };
    if a_bitrate <= b_bitrate {
        Some(a.clone())
    } else {
        b.cloned()
    }
}
