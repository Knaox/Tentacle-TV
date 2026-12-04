//! Le REÇU d'une app de boutique d'Apple (`Contents/_MASReceipt/receipt`) — sa LECTURE seulement,
//! pour une chose : l'ENVIRONNEMENT qu'il déclare (attribut 0). TestFlight y écrit
//! « ProductionSandbox », le Mac App Store « Production » (relevé le 04/12/2026 sur un build
//! TestFlight de macOS). Ce que l'app en fait est décidé par le moteur (`tentacle-core`
//! `app_update/store_origin.rs`) : un build de test peut apprendre qu'un build plus récent est
//! sur TestFlight ; une installation de l'App Store n'en entend jamais parler.
//!
//! Le reçu est un conteneur PKCS#7 (CMS `SignedData`) dont la charge est un ensemble d'attributs
//! `SEQUENCE { type INTEGER, version INTEGER, value OCTET STRING }`. On ne VÉRIFIE PAS sa
//! signature : rien ne s'achète ni ne se débloque ici — le pire qu'un reçu trafiqué obtiendrait
//! est un avis de mise à jour, sur la machine de celui qui l'a trafiqué.
//!
//! Lecteur DER minimal, sans dépendance : longueurs DÉFINIES seulement, tout le reste est
//! « illisible » (`None`) — jamais une panique, quel que soit le fichier.

use std::path::Path;

/// Un reçu fait quelques kilo-octets ; au-delà, ce n'en est pas un.
const MAX_RECEIPT_BYTES: u64 = 1 << 20;
/// 1.2.840.113549.1.7.2 — `signedData`.
const OID_SIGNED_DATA: &[u8] = &[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x07, 0x02];
/// L'attribut qui porte l'environnement du reçu.
const ATTRIBUTE_ENVIRONMENT: u32 = 0;

const SEQUENCE: u8 = 0x30;
const SET: u8 = 0x31;
const INTEGER: u8 = 0x02;
const OCTET_STRING: u8 = 0x04;
const OBJECT_ID: u8 = 0x06;
const CONTEXT_0: u8 = 0xA0;

/// Un élément DER : son étiquette, son contenu, et ce qui le suit.
fn element(input: &[u8]) -> Option<(u8, &[u8], &[u8])> {
    let (&tag, rest) = input.split_first()?;
    let (&first, rest) = rest.split_first()?;
    let (length, rest) = if first < 0x80 {
        (usize::from(first), rest)
    } else {
        // Forme longue : 1 à 4 octets de longueur ; la forme indéfinie (0x80) est refusée.
        let count = usize::from(first & 0x7F);
        if count == 0 || count > 4 || rest.len() < count {
            return None;
        }
        let (digits, rest) = rest.split_at(count);
        (
            digits
                .iter()
                .fold(0_usize, |sum, &digit| (sum << 8) | usize::from(digit)),
            rest,
        )
    };
    (rest.len() >= length).then(|| (tag, &rest[..length], &rest[length..]))
}

/// Le contenu de l'élément attendu en tête de `input`, et ce qui le suit.
fn expect(input: &[u8], wanted: u8) -> Option<(&[u8], &[u8])> {
    let (tag, body, rest) = element(input)?;
    (tag == wanted).then_some((body, rest))
}

/// Un petit entier positif (le type d'un attribut : 0, 2, 3… 1705).
fn small_integer(body: &[u8]) -> Option<u32> {
    (!body.is_empty() && body.len() <= 4 && body[0] < 0x80)
        .then(|| body.iter().fold(0_u32, |sum, &digit| (sum << 8) | u32::from(digit)))
}

/// La charge du conteneur : `ContentInfo { signedData, [0] SignedData { version, algorithmes,
/// encapContentInfo { data, [0] OCTET STRING } … } }`.
fn payload(receipt: &[u8]) -> Option<&[u8]> {
    let (content_info, _) = expect(receipt, SEQUENCE)?;
    let (oid, rest) = expect(content_info, OBJECT_ID)?;
    if oid != OID_SIGNED_DATA {
        return None;
    }
    let (wrapped, _) = expect(rest, CONTEXT_0)?;
    let (signed_data, _) = expect(wrapped, SEQUENCE)?;
    let (_version, rest) = expect(signed_data, INTEGER)?;
    let (_digests, rest) = expect(rest, SET)?;
    let (encapsulated, _) = expect(rest, SEQUENCE)?;
    let (_content_type, rest) = expect(encapsulated, OBJECT_ID)?;
    let (content, _) = expect(rest, CONTEXT_0)?;
    expect(content, OCTET_STRING).map(|(payload, _)| payload)
}

/// L'environnement que le reçu déclare (« Production », « ProductionSandbox »…) ; `None` : ce
/// n'est pas un reçu lisible, ou il n'en dit aucun.
pub fn receipt_environment(receipt: &[u8]) -> Option<String> {
    let (mut attributes, _) = expect(payload(receipt)?, SET)?;
    while !attributes.is_empty() {
        let (attribute, rest) = expect(attributes, SEQUENCE)?;
        attributes = rest;
        let (kind, after_kind) = expect(attribute, INTEGER)?;
        if small_integer(kind) != Some(ATTRIBUTE_ENVIRONMENT) {
            continue;
        }
        let (_version, after_version) = expect(after_kind, INTEGER)?;
        let (value, _) = expect(after_version, OCTET_STRING)?;
        // La valeur est elle-même une chaîne DER (UTF8String, IA5String, PrintableString).
        let (tag, text, _) = element(value)?;
        if !matches!(tag, 0x0C | 0x16 | 0x13) {
            return None;
        }
        return std::str::from_utf8(text).ok().map(str::to_owned);
    }
    None
}

/// Ce que le reçu de ce paquet (`<app>/Contents/_MASReceipt/receipt`) dit : `None` sans reçu ;
/// sinon son environnement (vide : un reçu qu'on ne sait pas lire).
pub fn bundle_receipt_environment(app: &Path) -> Option<String> {
    let file = app.join("Contents").join("_MASReceipt").join("receipt");
    let size = std::fs::metadata(&file).ok()?.len();
    if size > MAX_RECEIPT_BYTES {
        return Some(String::new());
    }
    let bytes = std::fs::read(&file).ok()?;
    Some(receipt_environment(&bytes).unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Encode un élément DER (forme courte, ou longue sur deux octets).
    fn tlv(tag: u8, body: &[u8]) -> Vec<u8> {
        let mut out = vec![tag];
        match body.len() {
            short @ 0..=127 => out.push(short as u8),
            long => out.extend([0x82, (long >> 8) as u8, long as u8]),
        }
        out.extend(body);
        out
    }

    fn attribute(kind: u16, value: &[u8]) -> Vec<u8> {
        let kind = if kind < 0x80 {
            vec![kind as u8]
        } else {
            kind.to_be_bytes().to_vec()
        };
        tlv(
            SEQUENCE,
            &[tlv(INTEGER, &kind), tlv(INTEGER, &[1]), tlv(OCTET_STRING, value)].concat(),
        )
    }

    /// Un reçu de la forme de ceux d'Apple, sans ses certificats ni sa signature.
    fn receipt(attributes: &[Vec<u8>]) -> Vec<u8> {
        let payload = tlv(SET, &attributes.concat());
        let data = [0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x07, 0x01];
        let encapsulated = tlv(
            SEQUENCE,
            &[tlv(OBJECT_ID, &data), tlv(CONTEXT_0, &tlv(OCTET_STRING, &payload))].concat(),
        );
        let digests = tlv(
            SET,
            &tlv(
                SEQUENCE,
                &tlv(OBJECT_ID, &[0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x01]),
            ),
        );
        let signed = tlv(
            SEQUENCE,
            &[tlv(INTEGER, &[1]), digests, encapsulated, tlv(SET, &[0; 300])].concat(),
        );
        tlv(
            SEQUENCE,
            &[tlv(OBJECT_ID, OID_SIGNED_DATA), tlv(CONTEXT_0, &signed)].concat(),
        )
    }

    fn with_environment(environment: &str) -> Vec<u8> {
        receipt(&[
            attribute(8, &tlv(0x16, b"")),
            attribute(2, &tlv(0x0C, b"com.tentacle.mobile")),
            attribute(3, &tlv(0x0C, b"1.50.0")),
            attribute(0, &tlv(0x0C, environment.as_bytes())),
            attribute(1705, &[0; 40]),
        ])
    }

    #[test]
    fn the_environment_is_read_from_attribute_zero() {
        assert_eq!(
            receipt_environment(&with_environment("ProductionSandbox")).as_deref(),
            Some("ProductionSandbox")
        );
        assert_eq!(
            receipt_environment(&with_environment("Production")).as_deref(),
            Some("Production")
        );
        // Sans attribut 0, ou avec une valeur qui n'est pas une chaîne : rien.
        assert_eq!(receipt_environment(&receipt(&[attribute(2, &tlv(0x0C, b"x"))])), None);
        assert_eq!(
            receipt_environment(&receipt(&[attribute(0, &tlv(INTEGER, &[1]))])),
            None
        );
        assert_eq!(receipt_environment(&receipt(&[])), None);
    }

    #[test]
    fn anything_else_is_unreadable_and_never_panics() {
        let good = with_environment("ProductionSandbox");
        // Tronqué n'importe où : illisible, jamais une lecture hors bornes.
        for cut in 0..good.len() {
            assert_eq!(receipt_environment(&good[..cut]), None, "coupé à {cut}");
        }
        // Chaque octet retourné : une réponse ou rien, jamais une panique.
        for at in 0..good.len() {
            let mut odd = good.clone();
            odd[at] ^= 0xFF;
            let _ = receipt_environment(&odd);
        }
        for junk in [
            &b""[..],
            b"pas un recu",
            &[0x30, 0x80, 0, 0],
            &[0x30, 0x84, 0xFF, 0xFF, 0xFF, 0xFF],
            &[0xFF; 64],
        ] {
            assert_eq!(receipt_environment(junk), None);
        }
        // Un autre conteneur (pas `signedData`) n'est pas un reçu.
        let mut other = good;
        let at = other
            .windows(OID_SIGNED_DATA.len())
            .position(|w| w == OID_SIGNED_DATA)
            .expect("l'identifiant");
        other[at + 8] = 0x03;
        assert_eq!(receipt_environment(&other), None);
    }

    #[test]
    fn a_bundle_without_a_receipt_says_none_and_an_odd_one_says_empty() {
        let dir = std::env::temp_dir().join(format!("tentacle-receipt-{}", std::process::id()));
        let app = dir.join("Banc.app");
        let holder = app.join("Contents").join("_MASReceipt");
        std::fs::create_dir_all(&holder).expect("le dossier");
        assert_eq!(bundle_receipt_environment(&app), None);
        std::fs::write(holder.join("receipt"), with_environment("ProductionSandbox")).expect("le reçu");
        assert_eq!(bundle_receipt_environment(&app).as_deref(), Some("ProductionSandbox"));
        std::fs::write(holder.join("receipt"), b"abime").expect("le reçu");
        assert_eq!(bundle_receipt_environment(&app).as_deref(), Some(""));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Essai SUR PIÈCE, facultatif : `TENTACLE_TEST_RECEIPT=<reçu> [TENTACLE_TEST_RECEIPT_SAYS=<mot>]`
    /// lit un vrai reçu (celui d'une app TestFlight installée, en lecture seule). Sans la
    /// variable, il ne fait rien.
    #[test]
    fn a_real_receipt_given_by_the_environment() {
        let Some(file) = std::env::var_os("TENTACLE_TEST_RECEIPT") else {
            return;
        };
        let read = receipt_environment(&std::fs::read(&file).expect("le reçu donné"));
        println!("reçu {} : environnement {read:?}", Path::new(&file).display());
        assert!(read.is_some(), "un vrai reçu dit son environnement");
        if let Ok(wanted) = std::env::var("TENTACLE_TEST_RECEIPT_SAYS") {
            assert_eq!(read.as_deref(), Some(wanted.as_str()));
        }
    }
}
