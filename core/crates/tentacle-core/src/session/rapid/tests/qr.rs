//! La matrice du QR code : sa forme (taille, lignes, signes) et les repères que
//! tout lecteur cherche d'abord — les trois carrés des coins. La preuve qu'un
//! VRAI lecteur la relit est au banc (`live_rapid`, décodeurs d'Apple).

use super::super::codes::build_link;
use super::super::qr::{RapidQr, encode};

const KEY: &str = "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8";

/// Un carré de repère de 7 × 7 dont le coin haut-gauche est (x, y) : bord noir,
/// anneau blanc, cœur noir de 3 × 3.
fn finder_at(qr: &RapidQr, x: usize, y: usize) -> bool {
    (0..7).all(|dy| {
        (0..7).all(|dx| {
            let ring = dx == 0 || dy == 0 || dx == 6 || dy == 6;
            let core = (2..=4).contains(&dx) && (2..=4).contains(&dy);
            qr.dark(x + dx, y + dy) == (ring || core)
        })
    })
}

#[test]
fn the_link_of_a_server_code_fits_in_41_to_49_modules_with_its_three_finders() {
    // Une adresse de serveur ordinaire (I-14 : le QR porte le serveur, plus le site).
    let link = build_link(
        Some("https://tentacle.exemple.fr"),
        "482913",
        Some(KEY),
        Some("0123456789abcdef0123456789abcdef"),
    );
    let qr = encode(&link).expect("le lien tient dans un QR code");
    assert!((41..=49).contains(&qr.size), "taille {}", qr.size);
    let side = usize::from(qr.size);
    assert_eq!(qr.rows.len(), side);
    assert!(
        qr.rows
            .iter()
            .all(|row| row.len() == side && row.bytes().all(|module| module == b'0' || module == b'1'))
    );
    assert!(finder_at(&qr, 0, 0));
    assert!(finder_at(&qr, side - 7, 0));
    assert!(finder_at(&qr, 0, side - 7));
    // Le quatrième coin n'a pas de repère : c'est lui qui donne le sens de lecture.
    assert!(!finder_at(&qr, side - 7, side - 7));
}

#[test]
fn the_same_link_always_gives_the_same_matrix_and_another_link_another() {
    let relay = build_link(None, "K7QF2M9A", Some(KEY), None);
    let server = build_link(Some("http://192.168.1.20:3000"), "482913", Some(KEY), None);
    assert_eq!(encode(&relay), encode(&relay));
    assert_ne!(encode(&relay), encode(&server));
}

#[test]
fn a_text_too_long_for_any_qr_code_gives_no_matrix_and_outside_is_white() {
    assert_eq!(encode(&"x".repeat(4_000)), None);
    let qr = encode("https://tentacletv.app/c#v=1&c=482913").expect("un lien court");
    let side = usize::from(qr.size);
    assert!(!qr.dark(side, 0) && !qr.dark(0, side) && !qr.dark(usize::MAX, usize::MAX));
}
