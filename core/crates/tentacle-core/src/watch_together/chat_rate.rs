//! Le DÉBIT du chat interactif — pendant de `types/watchTogetherChat.ts`
//! (shared, recopié par le serveur).
//!
//! Un SEAU À JETONS par membre et par sorte : une rafale jusqu'à la capacité,
//! puis le rythme soutenu. Le lecteur applique la règle AVANT d'envoyer, pour
//! ne jamais perdre un geste sans le savoir ; le serveur ignore en silence
//! au-delà. Avec SyncPlay il n'y a pas de chat : rien de ceci ne sert.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::js_num::{js_max, js_min};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WtRatePolicy {
    /// Ce qu'une rafale peut envoyer d'un coup.
    pub capacity: f64,
    /// Le rythme soutenu ensuite (jetons rendus par seconde).
    pub per_second: f64,
}

/// La sorte d'envoi : messages, réactions, GIF, « est en train d'écrire ».
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum WtChatRateKind {
    Message,
    Reaction,
    Gif,
    Typing,
}

impl WtChatRateKind {
    /// `WT_CHAT_RATES`.
    pub fn policy(self) -> WtRatePolicy {
        let (capacity, per_second) = match self {
            // Messages : une dizaine d'affilée, puis deux par seconde.
            Self::Message => (10.0, 2.0),
            // Réactions : une rafale de vingt, puis dix par seconde.
            Self::Reaction => (20.0, 10.0),
            // GIF : six d'affilée, puis un par seconde.
            Self::Gif => (6.0, 1.0),
            // « Est en train d'écrire » : au plus un par seconde en régime.
            Self::Typing => (3.0, 1.0),
        };
        WtRatePolicy { capacity, per_second }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize, TS)]
#[ts(export)]
pub struct WtRateBucket {
    pub tokens: f64,
    /// Instant du dernier calcul (ms).
    pub at: f64,
}

/// Prend un jeton s'il y en a : accordé ou non, et le seau à garder.
pub fn take_rate_token(bucket: Option<WtRateBucket>, policy: WtRatePolicy, now: f64) -> (bool, WtRateBucket) {
    let tokens = match bucket {
        Some(bucket) => {
            let elapsed_s = js_max(0.0, now - bucket.at) / 1000.0;
            js_min(policy.capacity, bucket.tokens + elapsed_s * policy.per_second)
        }
        None => policy.capacity,
    };
    if tokens < 1.0 {
        return (false, WtRateBucket { tokens, at: now });
    }
    (
        true,
        WtRateBucket {
            tokens: tokens - 1.0,
            at: now,
        },
    )
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;

    use super::*;
    use crate::parity;

    /// Une suite d'envois d'une même sorte, aux instants donnés.
    #[derive(Deserialize)]
    struct Input {
        kind: WtChatRateKind,
        at: Vec<f64>,
    }

    #[derive(Deserialize)]
    struct Step {
        allowed: bool,
        bucket: WtRateBucket,
    }

    #[test]
    fn matches_the_typescript_rule_on_the_shared_cases() {
        let cases = parity::load::<Input, Vec<Step>>("watch_together/chat_rate.cases.json");
        assert!(cases.len() >= 8, "le jeu de cas communs est trop mince");
        for case in cases {
            let policy = case.input.kind.policy();
            let mut bucket = None;
            for (index, (now, expected)) in case.input.at.iter().zip(&case.expected).enumerate() {
                let (allowed, next) = take_rate_token(bucket, policy, *now);
                assert_eq!(allowed, expected.allowed, "allowed[{index}] — {}", case.name);
                let same = super::super::close(next.tokens, expected.bucket.tokens) && next.at == expected.bucket.at;
                assert!(
                    same,
                    "bucket[{index}] — {} : {next:?} ≠ {:?}",
                    case.name, expected.bucket
                );
                bucket = Some(next);
            }
        }
    }
}
