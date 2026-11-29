//! Les RELANCES d'une coupure réseau : l'échelle des délais, et le compte des
//! coupures d'affilée par fichier.
//!
//! Portage à l'identique de `core/networkRetry.ts` et de la part pure de
//! `core/retry.ts` (`NETWORK_RETRY_DELAYS_MS`, `networkRetryDelay`).
//!
//! Une COUPURE réseau (flux coupé, serveur muet, 5xx) n'est pas une erreur :
//! c'est une pause système. Application derrière ou écran verrouillé, aucun
//! évènement ne la relevait : un transfert coupé une fois ne repartait JAMAIS
//! en arrière-plan (alpha mobile, 21/10). Il se relance donc SEUL, sans limite
//! de tentatives, à des intervalles qui s'allongent puis plafonnent à cinq
//! minutes.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::offline::rules::js_math::{js_max, js_min, js_same_value_zero as same_key};

/// L'échelle des relances d'une coupure : la dernière marche se répète.
pub const NETWORK_RETRY_DELAYS_MS: [f64; 6] = [5_000.0, 15_000.0, 30_000.0, 60_000.0, 120_000.0, 300_000.0];

/// Le délai de la tentative `attempt` (0 = la première) : la dernière marche
/// de l'échelle se répète. Échelle vide : aucune relance (`None`).
///
/// `immediate` : les premières tentatives repartent SANS délai — l'iPhone
/// derrière, où un minuteur ne sonnerait jamais (JavaScript suspendu), alors
/// que la tâche remise à la session d'arrière-plan attend elle-même le réseau.
pub fn network_retry_delay(attempt: f64, delays: &[f64], immediate: f64) -> Option<f64> {
    if delays.is_empty() {
        return None;
    }
    if js_max(0.0, attempt) < immediate {
        return Some(0.0);
    }
    // Exact : une échelle n'a jamais 2^53 marches.
    #[allow(clippy::cast_precision_loss)]
    let last = (delays.len() - 1) as f64;
    let index = js_min(js_max(0.0, attempt.trunc()), last);
    // `delays[NaN]` : rien.
    if index.is_nan() {
        return None;
    }
    // `index` est un entier de 0 à `last`.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    delays.get(index as usize).copied()
}

/// La fin d'un essai de transfert, réduite à ce que les relances en lisent
/// (`TransferEnd`) : `kind` (`complete`, `paused`, `canceled`, `failed`), le
/// `code` d'un échec, et l'attente demandée par le serveur.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineAttemptEnd {
    pub kind: String,
    #[serde(default)]
    #[ts(optional = nullable)]
    pub code: Option<String>,
    /// Le serveur a dit quand revenir (503 + `Retry-After`) : la relance part à l'heure dite.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub retry_after_ms: Option<f64>,
}

impl OfflineAttemptEnd {
    /// Une coupure réseau : la seule fin qui se relance seule.
    pub fn is_network_failure(&self) -> bool {
        self.kind == "failed" && self.code.as_deref() == Some("network")
    }
}

/// Le compte des coupures réseau d'affilée, par fichier, et l'échéance qui en
/// découle. Tenu EN MÉMOIRE seulement : un redémarrage repart de la première
/// marche, ce qui est exactement ce qu'on veut.
///
/// Une coupure arrivée APRÈS des octets reçus repart elle aussi de la première
/// marche : le serveur répondait. Une pause système voulue (Wi-Fi perdu) ne se
/// relance pas. Un serveur qui PRÉPARE et dit quand revenir n'est pas une
/// coupure : relance à l'heure dite, sans monter d'une marche.
#[derive(Clone, Debug, PartialEq)]
pub struct OfflineNetworkRetryLadder {
    delays: Vec<f64>,
    attempts: Vec<(f64, f64)>,
}

impl Default for OfflineNetworkRetryLadder {
    fn default() -> Self {
        Self::new(NETWORK_RETRY_DELAYS_MS.to_vec())
    }
}

impl OfflineNetworkRetryLadder {
    pub fn new(delays: Vec<f64>) -> Self {
        Self {
            delays,
            attempts: Vec::new(),
        }
    }

    fn forget(&mut self, file_id: f64) {
        self.attempts.retain(|(known, _)| !same_key(*known, file_id));
    }

    /// L'échéance de la relance d'une fin de transfert, `None` s'il n'y en a
    /// pas. `moved` : des octets sont arrivés pendant l'essai ; `immediate` :
    /// combien de tentatives repartent sans délai, MAINTENANT.
    pub fn due_at(
        &mut self,
        file_id: f64,
        end: &OfflineAttemptEnd,
        moved: bool,
        system_suspended: bool,
        now_ms: f64,
        immediate: f64,
    ) -> Option<f64> {
        if !end.is_network_failure() {
            self.forget(file_id);
            return None;
        }
        if system_suspended {
            return None;
        }
        if let Some(retry_after_ms) = end.retry_after_ms {
            self.forget(file_id);
            return Some(now_ms + retry_after_ms);
        }
        let known = self.attempts.iter_mut().find(|(known, _)| same_key(*known, file_id));
        let attempt = match known {
            Some(entry) => {
                let attempt = if moved { 0.0 } else { entry.1 };
                entry.1 = attempt + 1.0;
                attempt
            }
            None => {
                self.attempts.push((file_id, 1.0));
                0.0
            }
        };
        network_retry_delay(attempt, &self.delays, immediate).map(|delay| now_ms + delay)
    }
}
