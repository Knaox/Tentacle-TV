//! Les DÉPENDANCES ACCORDÉES aux domaines, telles qu'ils s'en servent — et la
//! preuve qu'elles rendent ce que rendait le moteur d'avant. Rien d'autre ici :
//! chaque domaine les appelle lui-même.
//!
//! - `unicode-normalization` : `String.prototype.normalize` de JavaScript ;
//! - `scrypt` : l'empreinte d'un code PIN, au format de celle du serveur
//!   (`scrypt$N$r$p$<sel en base64>$<empreinte en base64>`, `familyPins.ts`).

use unicode_normalization::UnicodeNormalization;

use crate::host::hex;

#[test]
fn nfd_and_nfc_are_those_of_javascript_normalize() {
    // "é".normalize("NFD") : la lettre, puis son accent.
    assert_eq!("é".nfd().collect::<String>(), "e\u{301}");
    assert_eq!(
        "Ça à l'été".nfd().collect::<String>(),
        "C\u{327}a a\u{300} l'e\u{301}te\u{301}"
    );
    // Une syllabe coréenne se décompose en ses lettres ; NFC recompose.
    assert_eq!("한".nfd().count(), 3);
    assert_eq!("e\u{301}".nfc().collect::<String>(), "é");
    // Sans accent : la décomposition, moins les marques combinantes (la
    // recherche « sans accents » du moteur d'avant).
    let bare: String = "Amélie Poulain"
        .nfd()
        .filter(|c| !unicode_normalization::char::is_combining_mark(*c))
        .collect();
    assert_eq!(bare, "Amelie Poulain");
}

/// L'empreinte de Node — `crypto.scryptSync("1234", "sel-de-test-1234", 32,
/// { N, r: 8, p: 1 })` —, relevée le 12/11/2026.
const NODE_HASH_N_1024: &str = "d06f178883f40ca9c8146573f1af7153d1c28ef064e3243b65c2ef5c05b0eb5b";
const NODE_HASH_SERVER_COST: &str = "17d1692ad41bed4c342f24c6be53b3136a24b010ff6e4b8484bbe6d9d6962940";

fn pin_hash(log_n: u8) -> String {
    // N s'écrit par son logarithme : 2^15 = 32 768, le coût du serveur.
    let params = scrypt::Params::new(log_n, 8, 1).expect("des paramètres valides");
    // La longueur de l'empreinte est celle du tampon : 32 octets, comme le serveur.
    let mut hash = [0_u8; 32];
    scrypt::scrypt(b"1234", b"sel-de-test-1234", &params, &mut hash).expect("un tampon de taille permise");
    hex(&hash)
}

#[test]
fn a_pin_hash_is_the_one_node_computes() {
    assert_eq!(pin_hash(10), NODE_HASH_N_1024);
}

/// Au coût RÉEL du serveur (N = 32 768, 32 Mo) : lent sans optimisation, donc
/// hors du passage ordinaire — `cargo test -- --ignored granted_deps`.
#[test]
#[ignore = "coût réel du serveur : plusieurs secondes sans optimisation"]
fn a_pin_hash_at_the_server_cost_is_the_one_node_computes() {
    assert_eq!(pin_hash(15), NODE_HASH_SERVER_COST);
}
