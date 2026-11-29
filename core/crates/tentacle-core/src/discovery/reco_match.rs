//! Le « % POUR VOUS » en connexion DIRECTE (F-22) — la CORRESPONDANCE d'un
//! titre recommandé, portage à l'identique de la règle du serveur
//! (`apps/backend/src/services/reco/poolMatch.ts` : `matchCeilingOf`,
//! `assignMatches`) : le rang dans le classement (95 en tête, 50 en queue),
//! plafonné par la proximité aux goûts, puis comprimé par la confiance du
//! profil — un compte qui a peu vu ne s'annonce pas « 94 % ». Module pur ;
//! parité : `core/parity/discovery/recoMatch.cases.json`.

use crate::watch_together::js_num::js_round;

/// Correspondance du premier et du dernier du classement.
pub const MATCH_TOP: f64 = 95.0;
pub const MATCH_TAIL: f64 = 50.0;
/// Proximité aux goûts qui autorise la correspondance pleine.
pub const MATCH_FULL_RELEVANCE: f64 = 0.5;
/// Correspondance d'un titre sans aucune proximité aux goûts, au mieux.
pub const MATCH_CEILING_FLOOR: f64 = 60.0;
/// Plafond d'un profil à peine assez fourni ; il remonte avec les signaux.
const MATCH_CONFIDENCE_FLOOR: f64 = 72.0;
const CONFIDENCE_MIN_SIGNALS: f64 = 5.0;
const CONFIDENCE_SCALE_SIGNALS: f64 = 15.0;

/// La meilleure correspondance qu'un profil de `signal_count` signaux peut annoncer
/// (`matchCeilingOf`) : 72 % au seuil du froid, ~83 % à 15, ~91 % à 30, 95 % au-delà de 60.
pub fn match_ceiling_of(signal_count: f64) -> f64 {
    let extra = (signal_count - CONFIDENCE_MIN_SIGNALS).max(0.0) / CONFIDENCE_SCALE_SIGNALS;
    MATCH_TOP - (MATCH_TOP - MATCH_CONFIDENCE_FLOOR) * (-extra).exp()
}

/// La correspondance de chaque entrée d'un classement (`assignMatches`) : `relevances` donne,
/// dans l'ordre du classement, la proximité aux goûts de chaque titre ; `signal_count` la
/// confiance du profil (`None` : pleine).
pub fn assign_matches(relevances: &[f64], signal_count: Option<f64>) -> Vec<f64> {
    let span = (relevances.len() as f64 - 1.0).max(1.0);
    let ceiling = signal_count.map_or(MATCH_TOP, match_ceiling_of);
    let squeeze = (ceiling - MATCH_TAIL) / (MATCH_TOP - MATCH_TAIL);
    relevances
        .iter()
        .enumerate()
        .map(|(index, relevance)| {
            let rank = MATCH_TOP - ((MATCH_TOP - MATCH_TAIL) * index as f64) / span;
            let kin = (relevance / MATCH_FULL_RELEVANCE).min(1.0);
            let raw = rank.min(MATCH_CEILING_FLOOR + (MATCH_TOP - MATCH_CEILING_FLOOR) * kin);
            js_round(MATCH_TAIL + (raw - MATCH_TAIL) * squeeze)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use serde_json::Value;

    use super::*;
    use crate::parity::{assert_same_json, load};

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Ranking {
        relevances: Vec<Option<f64>>,
        signal_count: Option<f64>,
    }

    #[test]
    fn a_ranking_gets_the_matches_the_server_gives() {
        let cases = load::<Ranking, Value>("discovery/recoMatch.cases.json");
        assert!(cases.len() >= 12);
        for case in cases {
            // Une proximité absente vaut zéro (`relevance ?? 0`).
            let relevances: Vec<f64> = case.input.relevances.iter().map(|value| value.unwrap_or(0.0)).collect();
            let matches = assign_matches(&relevances, case.input.signal_count);
            assert_same_json(&matches, &case.expected, &case.name);
        }
    }

    #[test]
    fn a_thin_profile_never_announces_a_full_match() {
        assert_eq!(js_round(match_ceiling_of(5.0)), 72.0);
        assert_eq!(js_round(match_ceiling_of(15.0)), 83.0);
        assert_eq!(js_round(match_ceiling_of(1_000.0)), 95.0);
        // La tête d'un classement, selon la confiance ; un titre sans proximité plafonne bas.
        assert_eq!(assign_matches(&[1.0, 1.0, 1.0], None), [95.0, 73.0, 50.0]);
        assert_eq!(assign_matches(&[1.0, 0.0], Some(5.0))[0], 72.0);
        assert_eq!(assign_matches(&[0.0], None), [60.0]);
    }
}
