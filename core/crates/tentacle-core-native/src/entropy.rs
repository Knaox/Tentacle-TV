//! Le hasard de l'hôte natif : le générateur du système, par le fournisseur
//! de chiffrement que le réseau emploie déjà (ring).

use std::time::{SystemTime, UNIX_EPOCH};

use rustls::crypto::SecureRandom;
use tentacle_core::host::Entropy;

pub struct SystemEntropy {
    source: &'static dyn SecureRandom,
}

impl SystemEntropy {
    pub fn new() -> Self {
        Self {
            source: rustls::crypto::ring::default_provider().secure_random,
        }
    }
}

impl Entropy for SystemEntropy {
    fn fill(&self, bytes: &mut [u8]) {
        if self.source.fill(bytes).is_err() {
            // Jamais vu sur nos plateformes. Plutôt qu'une panique ou des
            // zéros : une suite tirée de l'heure — elle ne sert qu'à nommer
            // (identifiants), jamais à chiffrer.
            fill_from_clock(bytes);
        }
    }
}

fn fill_from_clock(bytes: &mut [u8]) {
    let mut state = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0x9E37_79B9_7F4A_7C15, |elapsed| elapsed.as_nanos() as u64)
        | 1;
    for byte in bytes {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        *byte = (state >> 32) as u8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_draws_differ_and_the_fallback_fills_everything() {
        let entropy = SystemEntropy::new();
        let (mut first, mut second) = ([0_u8; 16], [0_u8; 16]);
        entropy.fill(&mut first);
        entropy.fill(&mut second);
        assert_ne!(first, second);
        let mut fallback = [0_u8; 32];
        fill_from_clock(&mut fallback);
        assert!(fallback.iter().any(|byte| *byte != 0));
    }
}
