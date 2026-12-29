//! L'EMPREINTE d'un code PIN local : scrypt, sel propre, au FORMAT de celle du
//! serveur Tentacle (`familyPins.ts`) — `scrypt$N$r$p$sel$empreinte`, sel et
//! empreinte en base64. Le jour où le serveur charge ce cœur, il vérifie ses
//! codes avec la même règle ; une empreinte du serveur se vérifie ici.
//!
//! Quatre chiffres ne résistent pas à un document volé (10 000 essais) : la
//! protection, c'est le blocage après cinq essais. L'empreinte évite seulement
//! que le code se lise.

use scrypt::{Params, scrypt};

use super::local_pin::PinHasher;
use crate::host::Random;

/// Le coût du serveur : N = 2^15, r = 8, p = 1, empreinte de 32 octets.
const LOG_N: u8 = 15;
const R: u32 = 8;
const P: u32 = 1;
const KEY_LENGTH: usize = 32;
const SALT_LENGTH: usize = 16;
/// Au-delà, une empreinte abîmée ferait travailler l'appareil pour rien.
const MAX_LOG_N: u8 = 17;
const MAX_KEY_LENGTH: usize = 64;
/// La mémoire que le serveur accepte de donner à une vérification (`maxmem` de `familyPins.ts`).
const MAX_MEMORY: u64 = 64 * 1024 * 1024;
/// Le parallélisme le plus grand qu'on calcule (le serveur écrit p = 1).
const MAX_P: u32 = 4;

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Base64 standard, avec son remplissage (`Buffer.toString("base64")`).
pub(crate) fn base64_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let block = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let index = [
            block[0] >> 2,
            (block[0] & 0x03) << 4 | block[1] >> 4,
            (block[1] & 0x0f) << 2 | block[2] >> 6,
            block[2] & 0x3f,
        ];
        for (position, value) in index.into_iter().enumerate() {
            out.push(if position <= chunk.len() {
                char::from(ALPHABET[usize::from(value)])
            } else {
                '='
            });
        }
    }
    out
}

/// Base64 standard, remplissage facultatif ; un caractère étranger : rien.
fn base64_decode(text: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    let (mut buffer, mut bits) = (0_u32, 0_u8);
    for byte in text.trim_end_matches('=').bytes() {
        let value = ALPHABET.iter().position(|known| *known == byte)?;
        buffer = buffer << 6 | u32::try_from(value).ok()?;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(u8::try_from(buffer >> bits & 0xff).ok()?);
        }
    }
    Some(out)
}

/// Deux empreintes égales ? Sans s'arrêter au premier octet différent.
fn same_bytes(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0_u8, |seen, (x, y)| seen | (x ^ y)) == 0
}

fn derive(pin: &str, salt: &[u8], log_n: u8, r: u32, p: u32, length: usize) -> Option<Vec<u8>> {
    let params = Params::new(log_n, r, p).ok()?;
    let mut key = vec![0_u8; length];
    scrypt(pin.as_bytes(), salt, &params, &mut key).ok()?;
    Some(key)
}

/// Le logarithme d'un N qui est une puissance de deux (`32768` → 15).
fn log_n_of(text: &str) -> Option<u8> {
    let n: u64 = text.parse().ok()?;
    (n.is_power_of_two() && n > 1)
        .then(|| u8::try_from(n.trailing_zeros()).ok())
        .flatten()
}

/// Un coût que le serveur saurait vérifier (S-22) : l'empreinte vient des préférences Jellyfin
/// du profil (`pin_sync`), son `r` et son `p` ne sont pas les nôtres. Mémoire d'OpenSSL :
/// `128 · r · (N + p + 2)` octets ; le temps croît avec `p · N · r`.
fn affordable(log_n: u8, r: u32, p: u32) -> bool {
    let memory = 128 * u64::from(r) * ((1_u64 << log_n) + u64::from(p) + 2);
    r >= 1 && (1..=MAX_P).contains(&p) && memory <= MAX_MEMORY
}

/// L'empreinte d'un code avec CE sel — le texte que le serveur écrirait.
pub fn seal_with_salt(pin: &str, salt: &[u8]) -> Option<String> {
    let key = derive(pin, salt, LOG_N, R, P, KEY_LENGTH)?;
    Some(format!(
        "scrypt${}${R}${P}${}${}",
        1_u64 << LOG_N,
        base64_encode(salt),
        base64_encode(&key)
    ))
}

/// Ce code est-il celui de cette empreinte ? La règle de `verifyPinHash` :
/// le coût se lit DANS l'empreinte. Abîmée, ou d'un coût démesuré : non.
pub fn verify_pin_hash(pin: &str, stored: &str) -> bool {
    let fields: Vec<&str> = stored.split('$').collect();
    let [scheme, n, r, p, salt, hash] = fields.as_slice() else {
        return false;
    };
    if *scheme != "scrypt" || salt.is_empty() || hash.is_empty() {
        return false;
    }
    let (Some(salt), Some(expected)) = (base64_decode(salt), base64_decode(hash)) else {
        return false;
    };
    let (Some(log_n), Ok(r), Ok(p)) = (log_n_of(n), r.parse::<u32>(), p.parse::<u32>()) else {
        return false;
    };
    if log_n > MAX_LOG_N || !affordable(log_n, r, p) || expected.is_empty() || expected.len() > MAX_KEY_LENGTH {
        return false;
    }
    derive(pin, &salt, log_n, r, p, expected.len()).is_some_and(|actual| same_bytes(&actual, &expected))
}

/// L'empreinte des codes PIN locaux : scrypt, sel tiré du hasard de l'hôte.
pub struct ScryptPinHasher {
    random: Random,
}

impl ScryptPinHasher {
    pub fn new(random: Random) -> Self {
        Self { random }
    }
}

impl PinHasher for ScryptPinHasher {
    fn seal(&self, pin: &str) -> String {
        // Les paramètres sont fixes et valides : une empreinte vide ne se vérifie jamais.
        seal_with_salt(pin, &self.random.bytes::<SALT_LENGTH>()).unwrap_or_default()
    }

    fn matches(&self, pin: &str, verifier: &str) -> bool {
        verify_pin_hash(pin, verifier)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Produite par Node comme le serveur (`crypto.scrypt`, N = 32768, r = 8,
    /// p = 1) pour le code « 1234 » et le sel 00 01 … 0f.
    const FROM_THE_SERVER: &str =
        "scrypt$32768$8$1$AAECAwQFBgcICQoLDA0ODw==$7KvtTdt1ER/7BLUaCnayGQy28DtgdlawhTZr9H94wZY=";

    /// La même, à bas coût (N = 16, r = 1) : le coût se lit DANS l'empreinte.
    const CHEAP: &str = "scrypt$16$1$1$AAECAwQFBgcICQoLDA0ODw==$XAbjCH4bMiAQyWkxefXPi7mM3jFB9pHl6AKBxtic1Kg=";

    #[test]
    fn it_writes_the_fingerprint_the_server_writes() {
        // Le même code, le même sel : le MÊME texte que celui du serveur. (Un seul
        // calcul au coût réel : scrypt est lent dans une compilation de test.)
        let salt: Vec<u8> = (0..16).collect();
        assert_eq!(seal_with_salt("1234", &salt).as_deref(), Some(FROM_THE_SERVER));
    }

    #[test]
    fn it_verifies_a_fingerprint_at_the_cost_it_carries() {
        assert!(verify_pin_hash("1234", CHEAP));
        assert!(!verify_pin_hash("1235", CHEAP));
        assert!(!verify_pin_hash("", CHEAP));
    }

    #[test]
    fn a_damaged_fingerprint_matches_nothing() {
        for stored in [
            "",
            "1234",
            "bcrypt$32768$8$1$AAECAwQFBgcICQoLDA0ODw==$7KvtTdt1ER/7BLUaCnayGQy28DtgdlawhTZr9H94wZY=",
            "scrypt$32768$8$1$$7KvtTdt1ER/7BLUaCnayGQy28DtgdlawhTZr9H94wZY=",
            "scrypt$32768$8$1$AAECAwQFBgcICQoLDA0ODw==$",
            "scrypt$1000$8$1$AAECAwQFBgcICQoLDA0ODw==$7KvtTdt1ER/7BLUaCnayGQy28DtgdlawhTZr9H94wZY=",
            // Un coût démesuré n'est pas calculé.
            "scrypt$1073741824$8$1$AAECAwQFBgcICQoLDA0ODw==$7KvtTdt1ER/7BLUaCnayGQy28DtgdlawhTZr9H94wZY=",
            "scrypt$32768$8$1$AAEC*wQF$7Kvt",
        ] {
            assert!(!verify_pin_hash("1234", stored), "{stored}");
        }
    }

    /// S-22 : l'empreinte vient des préférences Jellyfin DU PROFIL (`pin_sync`) : son `r` et
    /// son `p` ne sont pas les nôtres. Au-delà de ce que le serveur sait vérifier (`maxmem`
    /// de 64 Mio, `familyPins.ts`), rien n'est calculé — ni mémoire, ni temps.
    #[test]
    fn a_fingerprint_beyond_the_server_cost_is_refused_without_computing() {
        let salt = "AAECAwQFBgcICQoLDA0ODw==";
        let hash = "7KvtTdt1ER/7BLUaCnayGQy28DtgdlawhTZr9H94wZY=";
        for (n, r, p) in [(2_u64, 1_u32 << 19, 1_u32), (2, 1, 1 << 12), (32768, 8, 64)] {
            let stored = format!("scrypt${n}${r}${p}${salt}${hash}");
            let started = std::time::Instant::now();
            assert!(!verify_pin_hash("1234", &stored), "{stored}");
            let spent = started.elapsed();
            assert!(
                spent < std::time::Duration::from_millis(20),
                "{stored} calculée : {spent:?}"
            );
        }
    }

    #[test]
    fn base64_is_the_standard_one_with_padding() {
        for (bytes, text) in [
            (&b""[..], ""),
            (b"f", "Zg=="),
            (b"fo", "Zm8="),
            (b"foo", "Zm9v"),
            (b"foob", "Zm9vYg=="),
            (&[0xfb, 0xff][..], "+/8="),
        ] {
            assert_eq!(base64_encode(bytes), text);
            assert_eq!(base64_decode(text).as_deref(), Some(bytes));
        }
        assert_eq!(base64_decode("Zg").as_deref(), Some(&b"f"[..]));
        assert_eq!(base64_decode("Z g"), None);
    }
}
