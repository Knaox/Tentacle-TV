//! Le RÉSEAU du banc de précision : chaque message met une latence et une
//! gigue tirées d'une suite reproductible, et n'arrive jamais avant le
//! précédent du même sens (un canal ordonné, comme une socket). La même règle
//! que le banc TypeScript.

use serde_json::Value;

use super::super::messages::{WtClientMessage, WtServerMessage};
use super::super::syncplay::SyncPlayCall;
use super::player::Rng;

#[derive(Clone, Copy, Debug)]
pub struct NetSpec {
    pub base_ms: f64,
    pub jitter_ms: f64,
}

/// Ce qui voyage : d'un client vers le serveur, ou l'inverse.
pub enum Delivery {
    /// Canal Tentacle : un message de séance, un ping horodaté (heure locale du client).
    UpWt(usize, WtClientMessage),
    UpPing(usize, f64),
    /// SyncPlay : un appel, une demande d'heure (heure locale du départ).
    UpCall(usize, SyncPlayCall),
    UpUtc(usize, f64),
    DownWt(usize, WtServerMessage),
    /// `pong` : l'heure locale du ping, l'heure du serveur.
    DownPong(usize, f64, f64),
    /// Un message du WebSocket de Jellyfin.
    DownJf(usize, Value),
    /// La réponse de `GetUtcTime` : l'heure locale du départ, le corps.
    DownUtc(usize, f64, Value),
}

#[derive(Default)]
pub struct Net {
    queue: Vec<(f64, u64, Delivery)>,
    /// Dernière arrivée par sens et par client : (montant, descendant).
    last_arrival: Vec<(f64, f64)>,
    seq: u64,
}

impl Net {
    pub fn new(clients: usize) -> Self {
        Self {
            queue: Vec::new(),
            last_arrival: vec![(0.0, 0.0); clients],
            seq: 0,
        }
    }

    /// Envoie `delivery` sur le canal du client `client`, à l'heure `now` du monde.
    pub fn post(&mut self, client: usize, up: bool, spec: NetSpec, now: f64, rng: &mut Rng, delivery: Delivery) {
        let lane = &mut self.last_arrival[client];
        let last = if up { &mut lane.0 } else { &mut lane.1 };
        let at = (now + spec.base_ms + (rng.next() * (spec.jitter_ms + 1.0)).floor()).max(*last);
        *last = at;
        self.seq += 1;
        self.queue.push((at, self.seq, delivery));
    }

    /// Le prochain message arrivé à `now`, dans l'ordre d'arrivée puis d'envoi.
    pub fn pop_due(&mut self, now: f64) -> Option<Delivery> {
        let due = self.queue.iter().enumerate().filter(|(_, (at, _, _))| *at <= now);
        let (index, _) = due.min_by(|(_, a), (_, b)| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))?;
        Some(self.queue.remove(index).2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_message_never_overtakes_the_previous_one_on_its_lane() {
        let mut net = Net::new(1);
        let mut rng = Rng::new(7);
        let spec = NetSpec {
            base_ms: 10.0,
            jitter_ms: 80.0,
        };
        for t in 0..40 {
            net.post(0, true, spec, f64::from(t), &mut rng, Delivery::UpPing(0, f64::from(t)));
        }
        let mut order = Vec::new();
        for now in 0..400 {
            while let Some(Delivery::UpPing(_, sent)) = net.pop_due(f64::from(now)) {
                // Jamais avant sa latence de base.
                assert!(f64::from(now) >= sent + 10.0);
                order.push(sent);
            }
        }
        assert_eq!(order.len(), 40);
        assert!(
            order.windows(2).all(|pair| pair[0] < pair[1]),
            "l'ordre d'envoi est gardé"
        );
    }
}
