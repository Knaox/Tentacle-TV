//! Faut-il relire le réglage « Vous regardez encore ? » du compte ?
//!
//! Portage à l'identique de `playback/stillWatchingResync.ts` (api-client).
//! Une relecture par demi-minute suffit tant que la copie locale a déjà été
//! PROUVÉE par le serveur (`supported`). Tant qu'elle ne l'est pas, le
//! minuteur du lecteur reste éteint : la relecture part à chaque montage,
//! sans attendre — sinon une relecture « manquée » (magasin pas encore créé,
//! réseau coupé) laissait la fonction muette jusqu'au prochain passage par
//! les Réglages.

pub const STILL_WATCHING_RESYNC_MIN_INTERVAL_MS: f64 = 30_000.0;

pub fn should_resync_still_watching(supported: bool, last_resync_at: f64, now: f64) -> bool {
    if !supported {
        return true;
    }
    now - last_resync_at >= STILL_WATCHING_RESYNC_MIN_INTERVAL_MS
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;

    use super::*;
    use crate::parity;

    #[test]
    fn it_always_rereads_until_the_server_has_proven_the_setting() {
        assert!(should_resync_still_watching(false, 1_000.0, 1_001.0));
    }

    #[test]
    fn once_proven_one_reread_per_half_minute() {
        let at = |elapsed: f64| should_resync_still_watching(true, 1_000.0, 1_000.0 + elapsed);
        assert!(!at(STILL_WATCHING_RESYNC_MIN_INTERVAL_MS - 1.0));
        assert!(at(STILL_WATCHING_RESYNC_MIN_INTERVAL_MS));
    }

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Input {
        supported: bool,
        last_resync_at: f64,
        now: f64,
    }

    #[test]
    fn matches_the_typescript_rule_on_the_shared_cases() {
        let cases = parity::load::<Input, bool>("playback/stillWatching.resync.cases.json");
        assert!(cases.len() >= 50, "le jeu de cas communs est trop mince");
        for case in cases {
            let Input {
                supported,
                last_resync_at,
                now,
            } = case.input;
            assert_eq!(
                should_resync_still_watching(supported, last_resync_at, now),
                case.expected,
                "{}",
                case.name
            );
        }
    }
}
