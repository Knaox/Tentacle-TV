//! La mesure du débit, rattachée au TITRE qui l'a utilisée — pour que
//! l'épisode suivant ne joue jamais sur la photographie du précédent.
//!
//! Portage à l'identique de `itemBitrate.ts` (api-client). La mesure garde
//! son cache, mais elle « appartient » au premier titre qui la lit. Un AUTRE
//! titre (l'épisode suivant, un film relancé depuis l'accueil) la refait : la
//! connexion a pu changer, et la précédente avait peut-être été prise pendant
//! que le lecteur remplissait sa réserve. C'est elle qui décide si l'on
//! revient en lecture directe.
//!
//! Le démarrage attend la nouvelle mesure au plus `REMEASURE_WAIT_MS`.
//! Au-delà, le lien porte moins de ~10 Mb/s : l'ancienne mesure, déjà basse,
//! sert de repli — jamais de blocage, jamais de renégociation en cours de
//! lecture. La mesure prise à l'accueil n'appartient à aucun titre : le
//! premier lu la prend telle quelle, sans attendre.
//!
//! Le TypeScript tient le propriétaire dans une variable de module et fait
//! la mesure lui-même ; ici c'est une `struct` que l'appelant possède, qui
//! DIT quoi faire — la mesure (réseau) et l'attente (minuterie) sont à lui.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// L'attente d'une nouvelle mesure, au plus.
pub const REMEASURE_WAIT_MS: f64 = 2_500.0;

/// Qui possède la mesure, et quels titres en attendent une nouvelle.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ItemBitrateOwner {
    pub owner: Option<String>,
    /// Dans l'ordre où ils ont demandé (un `Set` de JavaScript).
    pub pending: Vec<String>,
}

/// Ce que le titre doit faire pour connaître son débit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ItemBitratePlan {
    /// Il possède la mesure (ou il est le premier lu) : celle du cache.
    UseCached,
    /// Un autre titre la possédait : en refaire une, attendue au plus
    /// `REMEASURE_WAIT_MS`, l'ancienne servant de repli.
    Remeasure,
}

/// Comment la nouvelle mesure s'est terminée.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export)]
pub enum RemeasureOutcome {
    /// Elle a répondu ; `None` : elle a échoué.
    Measured {
        #[serde(default)]
        #[ts(optional = nullable)]
        bitrate: Option<f64>,
    },
    /// Elle n'a pas répondu dans le délai.
    TimedOut,
}

impl ItemBitrateOwner {
    /// Le titre doit-il attendre une nouvelle mesure avant de choisir son flux ?
    pub fn pending_for(&self, item_id: &str) -> bool {
        self.pending.iter().any(|pending| pending == item_id)
            || self.owner.as_deref().is_some_and(|owner| owner != item_id)
    }

    /// Le titre demande son débit : il devient le propriétaire de la mesure.
    pub fn claim(&mut self, item_id: &str) -> ItemBitratePlan {
        let owned = self.owner.as_deref().is_none_or(|owner| owner == item_id);
        self.owner = Some(item_id.to_owned());
        if owned {
            return ItemBitratePlan::UseCached;
        }
        if !self.pending.iter().any(|pending| pending == item_id) {
            self.pending.push(item_id.to_owned());
        }
        ItemBitratePlan::Remeasure
    }

    /// La nouvelle mesure de ce titre est terminée (réponse, échec ou délai).
    pub fn settle(&mut self, item_id: &str) {
        self.pending.retain(|pending| pending != item_id);
    }

    /// Oublie le propriétaire de la mesure (changement de serveur, tests).
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

/// Le débit qui vaut après une nouvelle mesure : la sienne si elle a répondu,
/// sinon l'ancienne — jamais « aucune » quand on en avait une.
pub fn remeasured_bitrate(outcome: RemeasureOutcome, previous: Option<f64>) -> Option<f64> {
    match outcome {
        RemeasureOutcome::TimedOut => previous,
        RemeasureOutcome::Measured { bitrate } => bitrate.or(previous),
    }
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;

    use super::*;
    use crate::parity;

    #[test]
    fn the_first_title_takes_the_home_measure_without_waiting() {
        let mut owner = ItemBitrateOwner::default();
        assert!(!owner.pending_for("ep1"));
        assert_eq!(owner.claim("ep1"), ItemBitratePlan::UseCached);
        // Le même titre relu garde sa mesure.
        assert_eq!(owner.claim("ep1"), ItemBitratePlan::UseCached);
        assert!(!owner.pending_for("ep1"));
    }

    #[test]
    fn the_next_episode_measures_again_and_falls_back_on_the_old_one() {
        let mut owner = ItemBitrateOwner::default();
        owner.claim("ep1");
        assert!(owner.pending_for("ep2"));
        assert_eq!(owner.claim("ep2"), ItemBitratePlan::Remeasure);
        assert!(owner.pending_for("ep2"));
        owner.settle("ep2");
        assert!(!owner.pending_for("ep2"));
        let previous = Some(5_000_000.0);
        // Elle répond : on peut revenir en lecture directe.
        let fresh = RemeasureOutcome::Measured {
            bitrate: Some(40_000_000.0),
        };
        assert_eq!(remeasured_bitrate(fresh, previous), Some(40_000_000.0));
        // Trop lente, ou en échec : l'ancienne, jamais « aucune ».
        assert_eq!(remeasured_bitrate(RemeasureOutcome::TimedOut, previous), previous);
        assert_eq!(
            remeasured_bitrate(RemeasureOutcome::Measured { bitrate: None }, previous),
            previous
        );
    }

    /// Une suite de demandes, telle que le test de parité la joue contre le TypeScript.
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Step {
        item_id: String,
        cached: Option<f64>,
        /// `"timeout"`, un nombre, ou `null` (échec).
        fresh: serde_json::Value,
    }

    #[derive(Deserialize, Debug, PartialEq)]
    #[serde(rename_all = "camelCase")]
    struct StepExpected {
        pending_before: bool,
        remeasured: bool,
        bitrate: Option<f64>,
        pending_after: bool,
    }

    #[test]
    fn matches_the_typescript_rule_on_the_shared_sequences() {
        let cases = parity::load::<Vec<Step>, Vec<StepExpected>>("playback/itemBitrate.cases.json");
        assert!(cases.len() >= 20, "le jeu de cas communs est trop mince");
        for case in cases {
            let mut owner = ItemBitrateOwner::default();
            let got: Vec<StepExpected> = case
                .input
                .iter()
                .map(|step| {
                    let pending_before = owner.pending_for(&step.item_id);
                    let plan = owner.claim(&step.item_id);
                    let bitrate = match plan {
                        ItemBitratePlan::UseCached => step.cached,
                        ItemBitratePlan::Remeasure => {
                            let outcome = match &step.fresh {
                                serde_json::Value::String(_) => RemeasureOutcome::TimedOut,
                                value => RemeasureOutcome::Measured {
                                    bitrate: value.as_f64(),
                                },
                            };
                            owner.settle(&step.item_id);
                            remeasured_bitrate(outcome, step.cached)
                        }
                    };
                    StepExpected {
                        pending_before,
                        remeasured: plan == ItemBitratePlan::Remeasure,
                        bitrate,
                        pending_after: owner.pending_for(&step.item_id),
                    }
                })
                .collect();
            assert_eq!(got, case.expected, "{}", case.name);
        }
    }
}
