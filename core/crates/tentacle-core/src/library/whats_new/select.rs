//! QUELLES nouveautés montrer — portage à l'identique de
//! `apps/web/src/whatsNew/selectFeatures.ts` (`selectWhatsNewFeatures`,
//! `forAudience`, `forServer`, `forClient`) et de `isNewerVersion`
//! (`apps/web/src/lib/updateCheckers.ts`).

use std::collections::BTreeSet;

use super::model::{Release, SelectedFeature, Selection};

pub const WHATS_NEW_MAX_FEATURES: usize = 12;

/// `parseInt(n, 10) || 0` : les chiffres de tête, sinon 0.
fn part(text: &str) -> i64 {
    crate::text::js_parse_int_or_zero(text)
}

/// `a` est-elle plus récente que `b` ? (`v` de tête ignoré, parties manquantes = 0.)
pub fn is_newer_version(a: &str, b: &str) -> bool {
    let parse = |text: &str| -> Vec<i64> { text.strip_prefix('v').unwrap_or(text).split('.').map(part).collect() };
    let (pa, pb) = (parse(a), parse(b));
    for index in 0..pa.len().max(pb.len()) {
        let (x, y) = (pa.get(index).copied().unwrap_or(0), pb.get(index).copied().unwrap_or(0));
        if x != y {
            return x > y;
        }
    }
    false
}

/// Le PLANCHER d'un appareil qui n'a jamais rien noté (bureau GPUI, J-3) : la version de la
/// release qui précède la plus récente `≤ current` — sans version vue, seule la version courante
/// se montre, jamais le registre d'Electron (1.21 → 1.42, des écrans qui n'existent plus). `None` :
/// rien avant elle (le registre entier, c'est-à-dire elle seule).
pub fn unseen_floor(current: &str, releases: &[Release]) -> Option<&'static str> {
    let mut older: Vec<&'static str> = releases
        .iter()
        .map(|release| release.version)
        .filter(|version| !is_newer_version(version, current))
        .collect();
    older.sort_by(|a, b| {
        if is_newer_version(a, b) {
            std::cmp::Ordering::Less
        } else if is_newer_version(b, a) {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Equal
        }
    });
    older.get(1).copied()
}

/// Qui regarde, et ce que le serveur et l'appareil permettent.
pub struct Audience<'a> {
    pub is_admin: bool,
    /// Les capacités déclarées par le serveur.
    pub capabilities: &'a [&'a str],
    /// Les traits de l'appareil (`liquidGlass`, `liquidGlassPlayer`).
    pub traits: &'a [String],
}

/// Les nouveautés entre la version vue et la version courante (`seen < v ≤ current`),
/// plus récentes d'abord, plafonnées ; une nouveauté que ce compte, ce serveur ou
/// cet appareil n'a pas disparaît (sa version reste, vide). `None` ne borne pas.
pub fn select(
    current: Option<&str>,
    seen: Option<&str>,
    releases: &[Release],
    audience: &Audience<'_>,
    cap: usize,
) -> Selection {
    let mut kept: Vec<&Release> = releases
        .iter()
        .filter(|release| {
            seen.is_none_or(|seen| is_newer_version(release.version, seen))
                && current.is_none_or(|current| !is_newer_version(release.version, current))
        })
        .collect();
    // `sort` stable, du plus récent au plus ancien.
    kept.sort_by(|a, b| {
        if is_newer_version(a.version, b.version) {
            std::cmp::Ordering::Less
        } else if is_newer_version(b.version, a.version) {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Equal
        }
    });
    let features: Vec<SelectedFeature> = kept
        .iter()
        .flat_map(|release| {
            release
                .features
                .iter()
                .filter(|feature| audience.is_admin || !feature.admin_only)
                .filter(|feature| {
                    feature
                        .capability
                        .is_none_or(|key| audience.capabilities.contains(&key))
                })
                .filter(|feature| {
                    feature
                        .requires
                        .is_none_or(|name| audience.traits.iter().any(|known| known == name))
                })
                .map(|feature| SelectedFeature {
                    id: feature.id,
                    kind: feature.kind,
                    title_key: format!("{}_{}_title", feature.key_prefix, feature.id),
                    body_key: format!("{}_{}_body", feature.key_prefix, feature.id),
                    scene: feature.scene,
                    route: feature.route,
                    version: release.version,
                })
        })
        .collect();
    let versions: BTreeSet<&str> = features.iter().map(|feature| feature.version).collect();
    Selection {
        spans_releases: versions.len() > 1,
        features: features.into_iter().take(cap).collect(),
        from: seen.map(str::to_owned),
        to: kept.first().map(|release| release.version),
    }
}
