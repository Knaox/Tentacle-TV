//! Les BULLES de réactions à l'écran — pendant de
//! `watchTogether/ui/reactionBursts.ts` (shared).
//!
//! Une bulle STABLE par membre et contenu (elle pulse au lieu de renaître),
//! les comptes additionnés si deux entrées du même membre se chevauchent, le
//! nombre de bulles borné (les plus récentes), et une voie fixe.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, TS)]
#[ts(export)]
pub struct WtGifRef {
    pub url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub w: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub h: Option<f64>,
}

/// Une réaction reçue, telle que le chat partagé la tient.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WtReactionLike {
    pub key: String,
    pub user_id: String,
    pub username: String,
    #[serde(default)]
    #[ts(optional)]
    pub emoji: Option<String>,
    #[serde(default)]
    #[ts(optional)]
    pub gif: Option<WtGifRef>,
    /// Rafale déjà fusionnée par le chat partagé (absent : 1).
    #[serde(default)]
    #[ts(optional)]
    pub count: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WtReactionBurst {
    /// Stable tant que la rafale vit : membre + contenu.
    pub id: String,
    pub username: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub emoji: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub gif: Option<WtGifRef>,
    pub count: f64,
    /// Clé de la DERNIÈRE réaction : change à chaque nouvelle (la pulsation).
    pub last_key: String,
    /// Voie d'affichage, stable pour un `id`.
    pub lane: f64,
}

pub const REACTION_BURST_MAX: usize = 8;
pub const REACTION_LANES: u32 = 3;

/// Voie stable d'une rafale : somme des unités UTF-16 de l'identifiant
/// (`charCodeAt`), déterministe et sans état.
pub fn reaction_lane(id: &str, lanes: u32) -> u32 {
    let sum = id
        .encode_utf16()
        .fold(0_u32, |sum, unit| (sum + u32::from(unit)) % 9973);
    sum % lanes
}

pub fn reaction_bursts(reactions: &[WtReactionLike], max: usize) -> Vec<WtReactionBurst> {
    let mut bursts: Vec<WtReactionBurst> = Vec::new();
    for reaction in reactions {
        let content = match &reaction.gif {
            Some(gif) => format!("gif:{}", gif.url),
            None => format!("emoji:{}", reaction.emoji.as_deref().unwrap_or("")),
        };
        let id = format!("{}|{content}", reaction.user_id);
        let count = reaction.count.unwrap_or(1.0);
        if let Some(index) = bursts.iter().position(|burst| burst.id == id) {
            // La rafale la plus récemment nourrie passe en dernier (la plus « fraîche »).
            let mut burst = bursts.remove(index);
            burst.count += count;
            burst.last_key.clone_from(&reaction.key);
            bursts.push(burst);
        } else {
            bursts.push(WtReactionBurst {
                lane: f64::from(reaction_lane(&id, REACTION_LANES)),
                id,
                username: reaction.username.clone(),
                emoji: reaction.emoji.clone(),
                gif: reaction.gif.clone(),
                count,
                last_key: reaction.key.clone(),
            });
        }
    }
    // `slice(-max)` : les `max` dernières — et TOUTES quand `max` vaut 0 (`slice(-0)`).
    let skip = if max == 0 { 0 } else { bursts.len().saturating_sub(max) };
    bursts.split_off(skip)
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use serde_json::Value;

    use super::*;
    use crate::parity;

    #[derive(Deserialize)]
    struct Input {
        reactions: Vec<WtReactionLike>,
        max: Option<usize>,
    }

    #[test]
    fn matches_the_typescript_rule_on_the_shared_cases() {
        let cases = parity::load::<Input, Value>("watch_together/reaction_bursts.cases.json");
        assert!(cases.len() >= 8, "le jeu de cas communs est trop mince");
        for case in cases {
            let bursts = reaction_bursts(&case.input.reactions, case.input.max.unwrap_or(REACTION_BURST_MAX));
            let got = serde_json::to_value(bursts).unwrap();
            assert!(
                super::super::parity_eq(&got, &case.expected),
                "{} : {got} ≠ {}",
                case.name,
                case.expected
            );
        }
    }
}
