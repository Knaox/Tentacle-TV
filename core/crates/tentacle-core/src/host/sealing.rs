//! Le PLI SCELLÉ de l'hôte — ce dont la connexion rapide a besoin pour que la
//! session ne soit lisible que par l'appareil qui l'a demandée
//! (`session::rapid`) : une paire de clés X25519 tirée pour UNE tentative, la
//! clé publique donnée au serveur (et dessinée dans le QR code), le pli ouvert
//! à l'arrivée.
//!
//! Le cœur ne porte pas de chiffrement : l'hôte natif (mobile, TV, bureau) le
//! fait avec `ring` (`tentacle-core-native`, `sealing.rs`) ; une page web n'en
//! a pas (`None` : la session lui arrive sans pli, et son QR code ne porte que
//! le code) ; un test pose une doublure (`testing::FakeSealedBox`).
//!
//! X25519 (clé éphémère du serveur × clé de l'appareil) → HKDF-SHA256 (sel :
//! clé du serveur ‖ clé de l'appareil, étiquette `info`) → ChaCha20-Poly1305
//! (nonce de 12 octets, étiquette de 16 octets à la suite du chiffré) — ce que
//! fait le serveur (`apps/backend/src/quickConnect/sealing.ts`).
//!
//! La clé privée ne quitte jamais l'hôte, et ne sert qu'une fois.

/// La clé publique X25519 d'un appareil, ou celle (éphémère) d'un serveur.
pub type SealKey = [u8; 32];

pub trait SealedBox {
    /// Tire une paire de clés pour une tentative et rend sa clé publique ;
    /// `None` : l'hôte n'a pas pu (générateur du système indisponible).
    fn new_key(&self) -> Option<SealKey>;

    /// Ouvre un pli scellé pour `own` (une clé rendue par `new_key`) ; la clé
    /// privée est consommée. `None` : clé inconnue, ou pli qui n'est pas pour elle.
    fn open(&self, own: &SealKey, sender: &SealKey, nonce: &[u8; 12], ciphertext: &[u8], info: &str)
    -> Option<Vec<u8>>;
}
