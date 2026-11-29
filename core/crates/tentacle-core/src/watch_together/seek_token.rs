//! Le JETON d'un seek (`appareil:numéro`), pour les sauts rapides — pendant
//! de `types/watchTogetherSeekToken.ts` (shared, recopié par le serveur).
//!
//! Chaque appareil numérote ses seeks ; la salle renvoie le jeton du seek qui
//! a posé sa position. Un émetteur qui a DÉJÀ demandé plus loin reconnaît
//! l'écho d'un de ses seeks plus anciens et ne s'y recale pas.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct WtSeekToken {
    /// L'appareil (un tirage au chargement : un onglet = un appareil).
    pub device: String,
    /// Croissant par appareil.
    pub seq: f64,
}

/// `appareil:numéro`.
pub fn format_seek_token(token: &WtSeekToken) -> String {
    format!("{}:{}", token.device, token.seq)
}

/// Un jeton lisible, ou rien (absent, mal formé : client d'avant, entrée
/// hostile). La forme : `^([a-z0-9]{1,16}):(\d{1,9})$`.
pub fn parse_seek_token(value: Option<&str>) -> Option<WtSeekToken> {
    let (device, seq) = value?.split_once(':')?;
    let device_ok = (1..=16).contains(&device.len())
        && device
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit());
    let seq_ok = (1..=9).contains(&seq.len()) && seq.bytes().all(|byte| byte.is_ascii_digit());
    if !device_ok || !seq_ok {
        return None;
    }
    Some(WtSeekToken {
        device: device.to_owned(),
        seq: seq.parse().ok()?,
    })
}

/// `candidate` est-il un seek plus ANCIEN (ou le même) que `latest`, du même appareil ?
pub fn is_stale_seek_token(candidate: Option<&str>, latest: Option<&str>) -> bool {
    match (parse_seek_token(candidate), parse_seek_token(latest)) {
        (Some(a), Some(b)) => a.device == b.device && a.seq <= b.seq,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use serde_json::Value;

    use super::*;
    use crate::parity;

    #[derive(Deserialize)]
    struct Input {
        candidate: Value,
        latest: Value,
    }

    #[derive(Deserialize)]
    struct Expected {
        parsed: Option<WtSeekToken>,
        formatted: Option<String>,
        stale: bool,
    }

    #[test]
    fn matches_the_typescript_rule_on_the_shared_cases() {
        let cases = parity::load::<Input, Expected>("watch_together/seek_token.cases.json");
        assert!(cases.len() >= 20, "le jeu de cas communs est trop mince");
        for case in cases {
            // Ce qui n'est pas un texte n'est pas un jeton (`typeof value !== "string"`).
            let parsed = parse_seek_token(case.input.candidate.as_str());
            assert_eq!(parsed, case.expected.parsed, "parsed — {}", case.name);
            assert_eq!(
                parsed.as_ref().map(format_seek_token),
                case.expected.formatted,
                "formatted — {}",
                case.name
            );
            assert_eq!(
                is_stale_seek_token(case.input.candidate.as_str(), case.input.latest.as_str()),
                case.expected.stale,
                "stale — {}",
                case.name
            );
        }
    }
}
