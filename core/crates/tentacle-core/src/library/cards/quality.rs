//! Les BADGES DE QUALITÉ d'un titre — la règle de toutes les plateformes.
//! Portage à l'identique de `packages/shared/src/utils/qualityBadges.ts`.
//!
//! - « 4K » : une image d'au moins 3200 de large ou 2000 de haut ;
//! - la plage dynamique, UNE seule : Dolby Vision, à défaut HDR10+, HDR10, HDR ;
//! - « Dolby Atmos » dès qu'UNE piste audio le dit (profil ou titre) — jamais
//!   déduit du codec.
//!
//! Trois au plus, dans cet ordre. Les flux lus sont ceux de la source par
//! défaut — `MediaSources[0]`, sinon `MediaStreams`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::jellyfin::models::{MediaItem, MediaStream, TextOrNumber};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[ts(export)]
pub enum QualityBadgeKind {
    #[serde(rename = "4k")]
    FourK,
    #[serde(rename = "dolbyVision")]
    DolbyVision,
    #[serde(rename = "hdr10Plus")]
    Hdr10Plus,
    #[serde(rename = "hdr10")]
    Hdr10,
    #[serde(rename = "hdr")]
    Hdr,
    #[serde(rename = "dolbyAtmos")]
    DolbyAtmos,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct QualityBadge {
    pub kind: QualityBadgeKind,
    /// Le nom entier : « Dolby Vision ».
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub label: crate::wire::FixedStr,
    /// La forme courte, celle des puces du web : « VISION ».
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub short: crate::wire::FixedStr,
    /// L'accent de la marque — le 4K seul.
    pub accent: bool,
}

impl QualityBadge {
    pub const fn of(kind: QualityBadgeKind) -> Self {
        let (label, short) = match kind {
            QualityBadgeKind::FourK => ("4K", "4K"),
            QualityBadgeKind::DolbyVision => ("Dolby Vision", "VISION"),
            QualityBadgeKind::Hdr10Plus => ("HDR10+", "HDR10+"),
            QualityBadgeKind::Hdr10 => ("HDR10", "HDR10"),
            QualityBadgeKind::Hdr => ("HDR", "HDR"),
            QualityBadgeKind::DolbyAtmos => ("Dolby Atmos", "ATMOS"),
        };
        Self {
            kind,
            label,
            short,
            accent: matches!(kind, QualityBadgeKind::FourK),
        }
    }
}

const MIN_4K_WIDTH: i32 = 3200;
const MIN_4K_HEIGHT: i32 = 2000;

fn is_4k(video: Option<&MediaStream>) -> bool {
    let width = video.and_then(|v| v.width).unwrap_or(0);
    let height = video.and_then(|v| v.height).unwrap_or(0);
    width >= MIN_4K_WIDTH || height >= MIN_4K_HEIGHT
}

/// La plage dynamique d'une image. `VideoRangeType` arrive en chaîne, ou en
/// ENTIER sur certains points d'entrée : on ne devine pas l'index
/// d'énumération, on s'en tient alors au profil Dolby Vision et au drapeau
/// HDR10+, et un HDR10 nu passe sans badge plutôt qu'un SDR avec.
fn dynamic_range_of(video: Option<&MediaStream>) -> Option<QualityBadgeKind> {
    let video = video?;
    let range = video
        .video_range_type
        .as_ref()
        .and_then(TextOrNumber::as_text)
        .map(str::to_uppercase)
        .unwrap_or_default();
    let hdr10_plus = video.hdr10_plus_present_flag == Some(true);
    if range.is_empty() {
        if video.dv_profile.is_some() {
            return Some(QualityBadgeKind::DolbyVision);
        }
        return hdr10_plus.then_some(QualityBadgeKind::Hdr10Plus);
    }
    // « DOVIInvalid » : l'image reste en PQ, ce n'est pas du Dolby Vision.
    if range == "DOVIINVALID" {
        return Some(QualityBadgeKind::Hdr);
    }
    if range.starts_with("DOVI") {
        return Some(QualityBadgeKind::DolbyVision);
    }
    if range == "HDR10PLUS" || (range == "HDR10" && hdr10_plus) {
        return Some(QualityBadgeKind::Hdr10Plus);
    }
    if range == "HDR10" {
        return Some(QualityBadgeKind::Hdr10);
    }
    (range == "HLG" || range.contains("HDR")).then_some(QualityBadgeKind::Hdr)
}

/// `/\batmos\b/i` : le mot « atmos », sans égard à la casse, entre deux
/// limites de mot — celles de JavaScript, qui ne connaît de lettres qu'ASCII.
fn says_atmos(text: &str) -> bool {
    let bytes = text.as_bytes();
    let is_word = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'_';
    bytes.windows(5).enumerate().any(|(start, window)| {
        window.eq_ignore_ascii_case(b"atmos")
            && (start == 0 || !is_word(bytes[start - 1]))
            && bytes.get(start + 5).is_none_or(|next| !is_word(*next))
    })
}

fn has_atmos(streams: &[MediaStream]) -> bool {
    streams.iter().any(|stream| {
        stream.r#type.as_deref() == Some("Audio")
            && (says_atmos(stream.profile.as_deref().unwrap_or(""))
                || says_atmos(stream.display_title.as_deref().unwrap_or("")))
    })
}

/// Les badges que disent ces flux — dans l'ordre : 4K, plage, Atmos.
pub fn quality_badges_of_streams(streams: &[MediaStream]) -> Vec<QualityBadge> {
    let video = streams.iter().find(|stream| stream.r#type.as_deref() == Some("Video"));
    let mut kinds = Vec::new();
    if is_4k(video) {
        kinds.push(QualityBadgeKind::FourK);
    }
    kinds.extend(dynamic_range_of(video));
    if has_atmos(streams) {
        kinds.push(QualityBadgeKind::DolbyAtmos);
    }
    kinds.into_iter().map(QualityBadge::of).collect()
}

/// Les flux de la source par défaut ; `None` : l'item ne les porte pas.
pub fn default_media_streams(item: &MediaItem) -> Option<&[MediaStream]> {
    if let Some(source) = item.media_sources.as_ref().and_then(|sources| sources.first()) {
        return Some(source.media_streams.as_deref().unwrap_or(&[]));
    }
    item.media_streams.as_deref()
}

/// Les badges d'un titre, s'ils se lisent sans requête de plus : `None` quand
/// l'item ne porte pas ses flux (une grille, une série).
pub fn quality_badges_of(item: &MediaItem) -> Option<Vec<QualityBadge>> {
    default_media_streams(item).map(quality_badges_of_streams)
}

/// Ce qui tient dans `max_width` : les badges dans leur ordre, les derniers
/// retirés jusqu'à ce que la rangée tienne — le 4K d'abord. `width_of` mesure
/// une rangée telle que la plateforme la dessine ; rien ne tient : aucun.
pub fn fit_quality_badges(
    badges: &[QualityBadge],
    max_width: f64,
    width_of: impl Fn(&[QualityBadge]) -> f64,
) -> &[QualityBadge] {
    (1..=badges.len())
        .rev()
        .map(|count| &badges[..count])
        .find(|kept| width_of(kept) <= max_width)
        .unwrap_or(&[])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atmos_is_a_whole_word_whatever_its_case() {
        assert!(says_atmos("Dolby TrueHD + Dolby Atmos"));
        assert!(says_atmos("ATMOS"));
        assert!(says_atmos("VO (atmos)"));
        assert!(!says_atmos("Atmosphère"));
        assert!(!says_atmos("xatmos"));
        assert!(!says_atmos("atmos_2"));
        // Une lettre accentuée n'est pas une lettre pour `\b` : le mot est entier.
        assert!(says_atmos("éatmosé"));
    }
}
