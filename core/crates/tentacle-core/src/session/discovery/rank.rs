//! La NOTE d'une adresse essayée, et le choix de la meilleure — la règle de
//! `RecommendedServerDiscovery` (SDK Kotlin, relevé le 12/11) : jamais « le
//! premier qui répond », mais le premier EXCELLENT, sinon le premier BON.
//!
//! | Note | Quand |
//! |---|---|
//! | `bad` | pas de réponse, TLS refusé, pas un Jellyfin, version illisible |
//! | `old` | un Jellyfin sous la version que Tentacle exige |
//! | `slow` | un Jellyfin qui a mis plus de 1,5 s à répondre |
//! | `great` | le reste |
//!
//! Règle pure : elle reçoit ce qu'a donné chaque essai.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// La plus ancienne version de Jellyfin que Tentacle accepte en direct.
/// Choix de la nuit du 13/11 (posé à Damien) : 10.10.0 — les passages
/// (`/MediaSegments`) et Quick Connect tels que le cœur les emploie.
pub const MIN_JELLYFIN_VERSION: [u32; 3] = [10, 10, 0];
/// Au-delà, une réponse est « lente » (le seuil du SDK Kotlin).
pub const SLOW_ANSWER_MS: u64 = 1_500;

/// La note d'une adresse.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ConnectAddressScore")]
pub enum AddressScore {
    Bad,
    Old,
    Slow,
    Great,
}

/// Ce que l'essai d'une adresse a rendu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProbeOutcome {
    /// Une réponse de `/System/Info/Public`, et le temps qu'elle a pris.
    Answered {
        id: Option<String>,
        name: Option<String>,
        version: Option<String>,
        product: Option<String>,
        elapsed_ms: u64,
    },
    /// Pas de réponse lisible : le code de la cause (`timeout`, `tls`…).
    Failed(&'static str),
}

/// `10.11.2`, `10.11.0-rc1` → `[10, 11, 2]`, `[10, 11, 0]` ; illisible → `None`.
pub fn parse_version(raw: &str) -> Option<[u32; 3]> {
    let mut parts = raw.trim().split(['.', '-', '+']);
    let mut version = [0_u32; 3];
    for slot in &mut version {
        *slot = parts.next()?.parse().ok()?;
    }
    Some(version)
}

/// La note d'un essai, et la cause quand il ne vaut rien.
pub fn score(outcome: &ProbeOutcome) -> (AddressScore, Option<&'static str>) {
    let (id, version, product, elapsed_ms) = match outcome {
        ProbeOutcome::Failed(code) => return (AddressScore::Bad, Some(code)),
        ProbeOutcome::Answered {
            id,
            version,
            product,
            elapsed_ms,
            ..
        } => (id, version, product, *elapsed_ms),
    };
    // `ProductName` n'existe pas chez les plus anciens : seul un AUTRE produit écarte.
    if product.as_deref().is_some_and(|name| name != "Jellyfin Server") {
        return (AddressScore::Bad, Some("not_jellyfin"));
    }
    let Some(version) = version.as_deref().and_then(parse_version) else {
        return (AddressScore::Bad, Some("not_jellyfin"));
    };
    if version < MIN_JELLYFIN_VERSION {
        return (AddressScore::Old, Some("jellyfin_too_old"));
    }
    // Fait mesuré : un Jellyfin qui démarre répond 200 SANS `Id` (`server_info`).
    if id.as_deref().is_none_or(str::is_empty) {
        return (AddressScore::Bad, Some("jellyfin_starting"));
    }
    if elapsed_ms > SLOW_ANSWER_MS {
        return (AddressScore::Slow, None);
    }
    (AddressScore::Great, None)
}

/// L'adresse à retenir parmi des essais faits DANS L'ORDRE des candidats : la
/// première `great`, sinon la première `slow`. Une adresse `old` n'est jamais
/// retenue : l'écran dit la version exigée.
pub fn best(scores: &[AddressScore]) -> Option<usize> {
    scores
        .iter()
        .position(|score| *score == AddressScore::Great)
        .or_else(|| scores.iter().position(|score| *score == AddressScore::Slow))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answered(version: &str, elapsed_ms: u64) -> ProbeOutcome {
        ProbeOutcome::Answered {
            id: Some("id".into()),
            name: Some("Salon".into()),
            version: Some(version.into()),
            product: Some("Jellyfin Server".into()),
            elapsed_ms,
        }
    }

    #[test]
    fn versions_are_read_like_jellyfin_writes_them() {
        assert_eq!(parse_version("10.11.2"), Some([10, 11, 2]));
        assert_eq!(parse_version("10.11.0-rc1"), Some([10, 11, 0]));
        assert_eq!(parse_version("10.11"), None);
        assert_eq!(parse_version("dix"), None);
    }

    #[test]
    fn each_answer_gets_its_score() {
        assert_eq!(score(&answered("10.11.2", 80)), (AddressScore::Great, None));
        assert_eq!(score(&answered("10.11.2", 2_000)), (AddressScore::Slow, None));
        assert_eq!(
            score(&answered("10.9.11", 80)),
            (AddressScore::Old, Some("jellyfin_too_old"))
        );
        assert_eq!(score(&answered("??", 80)), (AddressScore::Bad, Some("not_jellyfin")));
        assert_eq!(score(&ProbeOutcome::Failed("tls")), (AddressScore::Bad, Some("tls")));
        let starting = ProbeOutcome::Answered {
            id: None,
            name: None,
            version: Some("10.11.2".into()),
            product: None,
            elapsed_ms: 10,
        };
        assert_eq!(score(&starting), (AddressScore::Bad, Some("jellyfin_starting")));
        let emby = ProbeOutcome::Answered {
            id: Some("id".into()),
            name: None,
            version: Some("4.8.0".into()),
            product: Some("Emby Server".into()),
            elapsed_ms: 10,
        };
        assert_eq!(score(&emby), (AddressScore::Bad, Some("not_jellyfin")));
    }

    #[test]
    fn the_first_great_wins_then_the_first_slow_never_an_old_one() {
        use AddressScore::*;
        assert_eq!(best(&[Bad, Slow, Great, Great]), Some(2));
        assert_eq!(best(&[Old, Slow, Bad]), Some(1));
        assert_eq!(best(&[Old, Bad]), None);
        assert_eq!(best(&[]), None);
    }
}
