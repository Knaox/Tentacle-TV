//! L'HORLOGE DU SERVEUR estimée depuis des échanges horodatés — pendant de
//! `socket/clockSync.ts` (api-client).
//!
//! Chaque échange donne `rtt = now − t` et `offset ≈ serverTime − (t + rtt/2)`
//! — l'hypothèse d'un trajet symétrique, comme NTP. L'échantillon au plus
//! PETIT aller-retour d'une fenêtre glissante est retenu (la gigue n'ajoute
//! que du retard, jamais de l'avance), les échantillons trop vieux sont
//! oubliés (les horloges dérivent), et un saut franc de l'horloge locale
//! vide la fenêtre.
//!
//! Le même estimateur sert les DEUX transports : les `pong` du canal Tentacle
//! et les échanges `GetUtcTime` de Jellyfin (`record_exchange`).

use serde::{Deserialize, Serialize};

use super::constants::{WT_CLOCK_JUMP_MS, WT_CLOCK_MAX_AGE_MS, WT_CLOCK_WINDOW};
use super::js_num::js_max;

#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
struct ClockSample {
    offset: f64,
    rtt: f64,
    at: f64,
}

/// La fenêtre d'échantillons d'UN appareil face à UN serveur.
#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize)]
pub struct ClockSync {
    samples: Vec<ClockSample>,
}

impl ClockSync {
    fn best(&self, now: f64) -> Option<&ClockSample> {
        let mut found: Option<&ClockSample> = None;
        for sample in &self.samples {
            if now - sample.at > WT_CLOCK_MAX_AGE_MS {
                continue;
            }
            if found.is_none_or(|best| sample.rtt < best.rtt) {
                found = Some(sample);
            }
        }
        found
    }

    /// Enregistre un `pong` horodaté (`t` = heure locale du ping, `server_time`
    /// = horloge du serveur, `now` = heure locale de la réception).
    pub fn record(&mut self, t: f64, server_time: f64, now: f64) {
        let rtt = js_max(0.0, now - t);
        self.push(server_time - (t + rtt / 2.0), rtt, now);
    }

    /// Enregistre un échange à QUATRE horodatages (Jellyfin `GetUtcTime`) :
    /// départ et retour locaux, réception et émission du serveur. Le temps
    /// passé DANS le serveur est retiré de l'aller-retour.
    pub fn record_exchange(&mut self, sent: f64, server_received: f64, server_sent: f64, received: f64) {
        let rtt = js_max(0.0, (received - sent) - (server_sent - server_received));
        self.push(
            ((server_received - sent) + (server_sent - received)) / 2.0,
            rtt,
            received,
        );
    }

    fn push(&mut self, offset: f64, rtt: f64, now: f64) {
        let jumped = self.best(now).is_some_and(|reference| {
            (offset - reference.offset).abs() > WT_CLOCK_JUMP_MS && rtt <= reference.rtt * 1.5 + 5.0
        });
        if jumped {
            self.samples.clear();
        }
        self.samples.push(ClockSample { offset, rtt, at: now });
        if self.samples.len() > WT_CLOCK_WINDOW {
            self.samples.remove(0);
        }
    }

    /// Décalage serveur − appareil (ms), rien sans échantillon récent.
    /// `server_now ≈ now + offset`.
    pub fn offset_ms(&self, now: f64) -> Option<f64> {
        self.best(now).map(|sample| sample.offset)
    }

    /// Aller-retour du meilleur échantillon (ms), rien s'il n'y en a pas.
    pub fn rtt_ms(&self, now: f64) -> Option<f64> {
        self.best(now).map(|sample| sample.rtt)
    }

    /// L'heure du serveur vue d'ici : l'heure locale plus le décalage (0 si non mesuré).
    pub fn server_now(&self, now: f64) -> f64 {
        now + self.offset_ms(now).unwrap_or(0.0)
    }

    /// Oublie tout (changement de serveur).
    pub fn reset(&mut self) {
        self.samples.clear();
    }
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;

    use super::*;
    use crate::parity;

    /// Une suite d'échanges, puis une lecture à `read_at`.
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Input {
        pongs: Vec<(f64, f64, f64)>,
        read_at: f64,
    }

    #[derive(Deserialize)]
    struct Expected {
        offset: Option<f64>,
        rtt: Option<f64>,
    }

    #[test]
    fn matches_the_typescript_rule_on_the_shared_cases() {
        let cases = parity::load::<Input, Expected>("watch_together/clock_sync.cases.json");
        assert!(cases.len() >= 12, "le jeu de cas communs est trop mince");
        for case in cases {
            let mut clock = ClockSync::default();
            for (t, server_time, now) in case.input.pongs {
                clock.record(t, server_time, now);
            }
            let same = |got: Option<f64>, expected: Option<f64>| match (got, expected) {
                (Some(got), Some(expected)) => super::super::close(got, expected),
                (None, None) => true,
                _ => false,
            };
            let (offset, rtt) = (clock.offset_ms(case.input.read_at), clock.rtt_ms(case.input.read_at));
            assert!(
                same(offset, case.expected.offset),
                "offset — {} : {offset:?}",
                case.name
            );
            assert!(same(rtt, case.expected.rtt), "rtt — {} : {rtt:?}", case.name);
        }
    }

    #[test]
    fn a_four_timestamp_exchange_removes_the_time_spent_in_the_server() {
        let mut clock = ClockSync::default();
        // Appareil en retard de 1 000 ms ; 20 ms aller, 30 ms dans le serveur, 20 ms retour.
        clock.record_exchange(5_000.0, 6_020.0, 6_050.0, 5_070.0);
        assert_eq!(clock.offset_ms(5_070.0), Some(1_000.0));
        assert_eq!(clock.rtt_ms(5_070.0), Some(40.0));
        assert_eq!(clock.server_now(5_070.0), 6_070.0);
    }
}
