//! Le PLI SCELLÉ de l'hôte natif (mobile, TV, bureau) — la connexion rapide
//! (`tentacle_core::session::rapid`) : une paire de clés X25519 par tentative,
//! la session ouverte par elle seule. `ring`, le fournisseur de chiffrement de
//! rustls : la même caisse sur iOS, tvOS, Android, macOS, Windows et Linux.
//!
//! Ce que fait le serveur (`apps/backend/src/quickConnect/sealing.ts`), relu ici :
//! X25519 (sa clé éphémère × la nôtre) → HKDF-SHA256 (sel : sa clé ‖ la nôtre,
//! étiquette `info`) → ChaCha20-Poly1305 (nonce de 12 octets, étiquette de 16
//! octets à la suite du chiffré).
//!
//! La clé privée ne sort jamais d'ici et ne sert qu'une fois (`ring` ne sait
//! d'ailleurs pas l'exporter). Quatre tentatives gardées au plus : un écran de
//! code quitté sans réponse ne laisse rien derrière lui.

use std::cell::RefCell;

use ring::rand::SystemRandom;
use ring::{aead, agreement, hkdf};
use tentacle_core::host::{SealKey, SealedBox};

const KEPT_ATTEMPTS: usize = 4;

#[derive(Default)]
pub struct RingSealedBox {
    keys: RefCell<Vec<(SealKey, agreement::EphemeralPrivateKey)>>,
}

impl SealedBox for RingSealedBox {
    fn new_key(&self) -> Option<SealKey> {
        let private = agreement::EphemeralPrivateKey::generate(&agreement::X25519, &SystemRandom::new()).ok()?;
        let public: SealKey = private.compute_public_key().ok()?.as_ref().try_into().ok()?;
        let mut keys = self.keys.borrow_mut();
        if keys.len() >= KEPT_ATTEMPTS {
            keys.remove(0);
        }
        keys.push((public, private));
        Some(public)
    }

    fn open(
        &self,
        own: &SealKey,
        sender: &SealKey,
        nonce: &[u8; 12],
        ciphertext: &[u8],
        info: &str,
    ) -> Option<Vec<u8>> {
        let private = {
            let mut keys = self.keys.borrow_mut();
            let index = keys.iter().position(|(public, _)| public == own)?;
            keys.remove(index).1
        };
        let peer = agreement::UnparsedPublicKey::new(&agreement::X25519, sender);
        agreement::agree_ephemeral(private, &peer, |shared| {
            open_with(shared, sender, own, nonce, ciphertext, info)
        })
        .ok()?
    }
}

/// La part qui suit l'échange de clés : la clé du pli dérivée du secret commun, puis l'ouverture.
fn open_with(
    shared: &[u8],
    sender: &SealKey,
    own: &SealKey,
    nonce: &[u8; 12],
    ciphertext: &[u8],
    info: &str,
) -> Option<Vec<u8>> {
    let mut salt = [0_u8; 64];
    salt[..32].copy_from_slice(sender);
    salt[32..].copy_from_slice(own);
    let info = [info.as_bytes()];
    // La clé extraite doit vivre le temps d'en tirer celle du pli.
    let extracted = hkdf::Salt::new(hkdf::HKDF_SHA256, &salt).extract(shared);
    let expanded = extracted.expand(&info, &aead::CHACHA20_POLY1305).ok()?;
    let key = aead::LessSafeKey::new(aead::UnboundKey::from(expanded));
    let mut buffer = ciphertext.to_vec();
    let opened = key
        .open_in_place(
            aead::Nonce::assume_unique_for_key(*nonce),
            aead::Aad::empty(),
            &mut buffer,
        )
        .ok()?;
    Some(opened.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    const INFO: &str = "tentacle-quick-connect-v1";

    /// Le pli que Node scelle — `crypto.hkdfSync("sha256", …)` puis `chacha20-poly1305` — pour un
    /// secret commun de 0x11, une clé de serveur de 0x22, une clé d'appareil de 0x33 et un nonce de
    /// 0x44 ; relevé le 24/11/2026.
    const NODE_SEALED: &str = "5bbc6fce40659a3fb75e4a890961518bd08ea1c5ad95261e801d3df277711550a9da8832";

    fn unhex(text: &str) -> Vec<u8> {
        (0..text.len() / 2)
            .map(|index| u8::from_str_radix(&text[index * 2..index * 2 + 2], 16).expect("de l'hexadécimal"))
            .collect()
    }

    #[test]
    fn the_fold_node_seals_opens_here() {
        let opened = open_with(
            &[0x11; 32],
            &[0x22; 32],
            &[0x33; 32],
            &[0x44; 12],
            &unhex(NODE_SEALED),
            INFO,
        );
        assert_eq!(opened.as_deref(), Some(br#"{"session":"device"}"#.as_slice()));
        // Un octet altéré, une autre étiquette, une autre clé : rien ne s'ouvre.
        let mut altered = unhex(NODE_SEALED);
        altered[0] ^= 1;
        assert_eq!(
            open_with(&[0x11; 32], &[0x22; 32], &[0x33; 32], &[0x44; 12], &altered, INFO),
            None
        );
        assert_eq!(
            open_with(
                &[0x11; 32],
                &[0x22; 32],
                &[0x33; 32],
                &[0x44; 12],
                &unhex(NODE_SEALED),
                "autre"
            ),
            None
        );
        assert_eq!(
            open_with(
                &[0x11; 32],
                &[0x22; 32],
                &[0x34; 32],
                &[0x44; 12],
                &unhex(NODE_SEALED),
                INFO
            ),
            None
        );
    }

    /// Scelle comme le serveur, avec les briques de `ring` : une clé éphémère, le même sel, la même étiquette.
    fn seal_for(recipient: &SealKey, plaintext: &[u8]) -> (SealKey, [u8; 12], Vec<u8>) {
        let private =
            agreement::EphemeralPrivateKey::generate(&agreement::X25519, &SystemRandom::new()).expect("une clé");
        let epk: SealKey = private
            .compute_public_key()
            .expect("sa clé publique")
            .as_ref()
            .try_into()
            .expect("32 octets");
        let peer = agreement::UnparsedPublicKey::new(&agreement::X25519, recipient);
        let nonce = [9_u8; 12];
        let sealed = agreement::agree_ephemeral(private, &peer, |shared| {
            let mut salt = [0_u8; 64];
            salt[..32].copy_from_slice(&epk);
            salt[32..].copy_from_slice(recipient);
            let info = [INFO.as_bytes()];
            let extracted = hkdf::Salt::new(hkdf::HKDF_SHA256, &salt).extract(shared);
            let expanded = extracted
                .expand(&info, &aead::CHACHA20_POLY1305)
                .expect("la clé du pli");
            let key = aead::LessSafeKey::new(aead::UnboundKey::from(expanded));
            let mut buffer = plaintext.to_vec();
            key.seal_in_place_append_tag(
                aead::Nonce::assume_unique_for_key(nonce),
                aead::Aad::empty(),
                &mut buffer,
            )
            .expect("le pli");
            buffer
        })
        .expect("l'échange");
        (epk, nonce, sealed)
    }

    #[test]
    fn a_key_opens_its_own_fold_once_and_no_other() {
        let sealing = RingSealedBox::default();
        let own = sealing.new_key().expect("une clé");
        let other = sealing.new_key().expect("une autre");
        assert_ne!(own, other);
        let (epk, nonce, sealed) = seal_for(&own, b"la session");
        // Le pli d'une autre clé ne s'ouvre pas — et consomme cette clé-là.
        assert_eq!(sealing.open(&other, &epk, &nonce, &sealed, INFO), None);
        assert_eq!(
            sealing.open(&own, &epk, &nonce, &sealed, INFO).as_deref(),
            Some(b"la session".as_slice())
        );
        // La clé privée a servi : elle n'existe plus.
        assert_eq!(sealing.open(&own, &epk, &nonce, &sealed, INFO), None);
        // Une clé jamais tirée ici n'ouvre rien.
        assert_eq!(sealing.open(&[1; 32], &epk, &nonce, &sealed, INFO), None);
    }

    #[test]
    fn only_the_last_attempts_are_kept() {
        let sealing = RingSealedBox::default();
        let first = sealing.new_key().expect("une clé");
        for _ in 0..KEPT_ATTEMPTS {
            sealing.new_key().expect("une clé");
        }
        let (epk, nonce, sealed) = seal_for(&first, b"trop tard");
        assert_eq!(sealing.open(&first, &epk, &nonce, &sealed, INFO), None);
    }
}
