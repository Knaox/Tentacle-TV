//! Le hasard de l'hôte web : `crypto.getRandomValues`, celui de la page, d'un
//! Worker ou de Node.

use tentacle_core::host::Entropy;

use crate::js::{get_random_values, math_random};

/// `getRandomValues` refuse plus de 65 536 octets d'un coup.
const MAX_CHUNK: usize = 65_536;

pub struct JsEntropy;

impl Entropy for JsEntropy {
    fn fill(&self, bytes: &mut [u8]) {
        for chunk in bytes.chunks_mut(MAX_CHUNK) {
            if get_random_values(chunk).is_err() {
                // Un moteur sans `crypto` (jamais vu sur nos cibles) : le
                // hasard ordinaire — il ne sert qu'à nommer, jamais à chiffrer.
                for byte in chunk.iter_mut() {
                    *byte = (math_random() * 256.0) as u8;
                }
            }
        }
    }
}
