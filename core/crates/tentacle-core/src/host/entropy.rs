//! L'ALÉA du cœur — injecté, comme l'horloge : une règle qui tire au sort
//! (identifiant d'appareil, lecture aléatoire, jeton d'un saut) le demande à
//! l'hôte, et un test lui donne une suite connue d'avance.

use std::rc::Rc;

/// Ce que l'hôte prête pour le hasard : des octets que personne ne peut
/// prédire (le générateur du système, celui du navigateur).
pub trait Entropy {
    fn fill(&self, bytes: &mut [u8]);
}

/// Le hasard tel que les domaines s'en servent (`context.random`).
#[derive(Clone)]
pub struct Random {
    entropy: Rc<dyn Entropy>,
}

impl Random {
    pub fn new(entropy: Rc<dyn Entropy>) -> Self {
        Self { entropy }
    }

    pub fn bytes<const N: usize>(&self) -> [u8; N] {
        let mut bytes = [0_u8; N];
        self.entropy.fill(&mut bytes);
        bytes
    }

    /// Un identifiant `xxxxxxxx-xxxx-4xxx-yxxx-xxxxxxxxxxxx` — le
    /// `crypto.randomUUID()` du moteur d'avant.
    pub fn uuid_v4(&self) -> String {
        let mut bytes = self.bytes::<16>();
        bytes[6] = (bytes[6] & 0x0f) | 0x40; // version 4
        bytes[8] = (bytes[8] & 0x3f) | 0x80; // variante 1
        let hex = hex(&bytes);
        format!(
            "{}-{}-{}-{}-{}",
            &hex[0..8],
            &hex[8..12],
            &hex[12..16],
            &hex[16..20],
            &hex[20..32]
        )
    }

    /// Un nombre de [0, 1) — le `Math.random()` du moteur d'avant : 53 bits
    /// de hasard, la précision d'un flottant.
    pub fn unit(&self) -> f64 {
        let bits = u64::from_le_bytes(self.bytes::<8>()) >> 11;
        bits as f64 / (1_u64 << 53) as f64
    }

    /// Un entier de [0, `bound`) ; 0 si `bound` vaut 0. C'est
    /// `Math.floor(Math.random() * bound)`.
    pub fn below(&self, bound: usize) -> usize {
        ((self.unit() * bound as f64) as usize).min(bound.saturating_sub(1))
    }

    /// `length` octets de hasard, en hexadécimal (2 caractères par octet).
    pub fn hex(&self, length: usize) -> String {
        let mut bytes = vec![0_u8; length];
        self.entropy.fill(&mut bytes);
        hex(&bytes)
    }
}

/// Des octets en hexadécimal minuscule.
pub fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut text = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        text.push(DIGITS[usize::from(byte >> 4)] as char);
        text.push(DIGITS[usize::from(byte & 0x0f)] as char);
    }
    text
}

#[cfg(test)]
mod tests {
    use crate::host::testing::TestHost;

    #[test]
    fn a_uuid_has_the_shape_and_the_bits_of_version_four() {
        let host = TestHost::new();
        let random = host.context().random;
        let first = random.uuid_v4();
        let parts: Vec<&str> = first.split('-').collect();
        assert_eq!(
            parts.iter().map(|part| part.len()).collect::<Vec<_>>(),
            vec![8, 4, 4, 4, 12]
        );
        assert!(parts[2].starts_with('4'));
        assert!(matches!(parts[3].as_bytes()[0], b'8' | b'9' | b'a' | b'b'));
        assert_ne!(first, random.uuid_v4(), "deux tirages diffèrent");
    }

    #[test]
    fn the_test_sequence_is_the_same_on_every_run() {
        let first = TestHost::new().context().random.uuid_v4();
        let second = TestHost::new().context().random.uuid_v4();
        assert_eq!(first, second, "le hasard d'un test est connu d'avance");
    }

    #[test]
    fn a_unit_draw_stays_below_one_and_a_bounded_draw_below_its_bound() {
        let host = TestHost::new();
        let random = host.context().random;
        for _ in 0..500 {
            let unit = random.unit();
            assert!((0.0..1.0).contains(&unit));
            assert!(random.below(7) < 7);
        }
        assert_eq!(random.below(0), 0);
        assert_eq!(random.hex(3).len(), 6);
    }
}
