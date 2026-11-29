//! Cryptographie de la mise à jour : signature ed25519 (comme Sparkle « EdDSA ») et
//! empreinte SHA-256, par `ring` — déjà dans le verrou (rustls du moteur) : aucune
//! bibliothèque de plus. Portage de `apps/desktop-cef/src/update/crypto.cpp`.

use ring::digest;
use ring::signature::{ED25519, UnparsedPublicKey};

pub type PublicKey = [u8; 32];

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Base64 standard, avec ou sans « = ». `None` si le texte est mal formé.
pub fn base64_decode(text: &str) -> Option<Vec<u8>> {
    let text = text.trim_end_matches('=');
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    let (mut buffer, mut bits) = (0_u32, 0_u32);
    for byte in text.bytes() {
        let value = ALPHABET.iter().position(|c| *c == byte)? as u32;
        buffer = (buffer << 6) | value;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buffer >> bits) as u8);
            buffer &= (1 << bits) - 1;
        }
    }
    // Un reste de plus de 4 bits (ou non nul) : texte tronqué.
    (bits < 6 && buffer == 0).then_some(out)
}

pub fn base64_encode(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let n = chunk
            .iter()
            .enumerate()
            .fold(0_u32, |acc, (i, b)| acc | (u32::from(*b) << (16 - 8 * i)));
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(ALPHABET[((n >> (18 - 6 * i)) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

pub fn public_key_from_base64(text: &str) -> Option<PublicKey> {
    base64_decode(text)?.try_into().ok()
}

/// Vrai seulement si `signature` (64 octets) signe exactement `message` avec `key`.
pub fn verify_ed25519(key: &PublicKey, message: &[u8], signature: &[u8]) -> bool {
    signature.len() == 64 && UnparsedPublicKey::new(&ED25519, key).verify(message, signature).is_ok()
}

/// Empreinte en flux (téléchargement) ; `hex()` termine le calcul.
pub struct Sha256(digest::Context);

impl Default for Sha256 {
    fn default() -> Self {
        Self(digest::Context::new(&digest::SHA256))
    }
}

impl Sha256 {
    pub fn update(&mut self, data: &[u8]) {
        self.0.update(data);
    }

    pub fn hex(self) -> String {
        self.0.finish().as_ref().iter().map(|b| format!("{b:02x}")).collect()
    }
}

pub fn is_sha256_hex(text: &str) -> bool {
    text.len() == 64 && text.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Deux empreintes hexadécimales, sans fuite de temps et sans égard à la casse.
pub fn same_digest(a: &str, b: &str) -> bool {
    if !is_sha256_hex(a) || !is_sha256_hex(b) {
        return false;
    }
    a.bytes().zip(b.bytes()).fold(0_u8, |acc, (x, y)| {
        acc | (x.to_ascii_lowercase() ^ y.to_ascii_lowercase())
    }) == 0
}
