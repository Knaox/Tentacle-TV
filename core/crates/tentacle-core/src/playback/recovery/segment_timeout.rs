//! Un SEGMENT qui tarde — AVPlayer a abandonné l'élément faute de réponse du
//! serveur.
//!
//! Portage à l'identique de `player/segmentTimeout.ts` (tv-core). Mesuré au
//! simulateur (2026-10-02, transcodage simulé à ×0,3, premier segment à
//! 40 s) : chaque requête de segment est abandonnée au bout de ~6 s (la durée
//! cible) et redemandée ; sans premier segment au bout de ~40 s, l'élément
//! échoue en -12889 (CoreMedia : « pas de réponse pour le fichier média »).
//! Un délai réseau dépassé (-1001, « timed out ») dit la même chose.
//!
//! Sur un TRANSCODAGE, ce n'est ni une panne ni un refus : le serveur
//! travaille encore. Relancer une session neuve tuait ce qu'il avait déjà
//! fait ; on recharge la MÊME session, où le travail fait attend.

use super::js_text::{contains_before_boundary, contains_whole_word};

/// `/-12889\b|-1001\b|\btimed out\b/i`.
pub fn is_segment_timeout(error: &str) -> bool {
    contains_before_boundary(error, "-12889")
        || contains_before_boundary(error, "-1001")
        || contains_whole_word(error, "timed out")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parity;

    #[test]
    fn the_trace_measured_on_the_simulator_and_a_network_timeout_are_segment_timeouts() {
        assert!(is_segment_timeout(
            "The operation couldn’t be completed. (CoreMediaErrorDomain error -12889.)"
        ));
        assert!(is_segment_timeout("The request timed out."));
        assert!(is_segment_timeout("NSURLErrorDomain error -1001"));
    }

    #[test]
    fn neither_a_refused_connection_nor_a_format_nor_a_neighbour_code() {
        assert!(!is_segment_timeout(
            "Could not connect to the server. (NSURLErrorDomain error -1004.)"
        ));
        assert!(!is_segment_timeout("Could not open: Cannot Decode"));
        assert!(!is_segment_timeout("CoreMediaErrorDomain error -128890"));
        assert!(!is_segment_timeout("http=401"));
    }

    #[test]
    fn matches_the_typescript_rule_on_the_shared_cases() {
        let cases = parity::load::<String, bool>("playback/recovery.segmentTimeout.cases.json");
        assert!(cases.len() >= 50, "le jeu de cas communs est trop mince");
        for case in cases {
            assert_eq!(is_segment_timeout(&case.input), case.expected, "{}", case.name);
        }
    }
}
