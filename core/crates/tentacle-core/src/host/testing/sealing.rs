//! La doublure du pli scellé : aucune cryptographie, de quoi éprouver le
//! CHEMIN (la clé donnée, le pli exigé, son contenu lu).
//!
//! `new_key` rend une clé connue (`FakeSealedBox::KEY`) ; un « pli » est son
//! contenu tel quel, et ne s'ouvre que pour cette clé, une fois. Le vrai
//! chiffrement s'éprouve dans `tentacle-core-native` (`sealing.rs`).

use std::cell::Cell;

use crate::host::sealing::{SealKey, SealedBox};

#[derive(Default)]
pub struct FakeSealedBox {
    issued: Cell<bool>,
    unavailable: Cell<bool>,
}

impl FakeSealedBox {
    pub const KEY: SealKey = [7; 32];

    /// L'hôte ne sait pas tirer de clé.
    pub fn fail(&self) {
        self.unavailable.set(true);
    }
}

impl SealedBox for FakeSealedBox {
    fn new_key(&self) -> Option<SealKey> {
        if self.unavailable.get() {
            return None;
        }
        self.issued.set(true);
        Some(Self::KEY)
    }

    fn open(
        &self,
        own: &SealKey,
        _sender: &SealKey,
        _nonce: &[u8; 12],
        ciphertext: &[u8],
        _info: &str,
    ) -> Option<Vec<u8>> {
        (own == &Self::KEY && self.issued.replace(false)).then(|| ciphertext.to_vec())
    }
}
