//! Les essais de la pochette (`artwork.rs`).

use super::*;

#[test]
fn la_teinte_du_repli_est_stable() {
    assert_eq!(fallback_tone("Daft Punk"), fallback_tone("Daft Punk"));
    assert!((0..FALLBACK_TONES).contains(&fallback_tone("x")));
}

#[test]
fn chaque_case_d_angle_de_la_mosaique_prend_le_rayon_de_son_coin() {
    let r = px(8.0);
    assert_eq!(mosaic_corner(0, r).top_left, r);
    assert_eq!(mosaic_corner(1, r).top_right, r);
    assert_eq!(mosaic_corner(2, r).bottom_left, r);
    assert_eq!(mosaic_corner(3, r).bottom_right, r);
    // Les coins intérieurs restent carrés.
    assert_eq!(mosaic_corner(0, r).bottom_right, px(0.0));
    assert_eq!(mosaic_corner(3, r).top_left, px(0.0));
}

#[test]
fn un_article_ne_fait_pas_l_initiale() {
    assert_eq!(initial_of("The Beatles"), "B");
    assert_eq!(initial_of("Indochine"), "I");
}

#[test]
fn une_vignette_demande_sa_taille_au_coeur() {
    assert_eq!(
        sized("/api/music/artwork/a?tag=t", 128),
        "/api/music/artwork/a?tag=t&size=128"
    );
    assert_eq!(sized("https://x.org/a.jpg", 128), "https://x.org/a.jpg");
}

#[test]
fn une_pochette_qui_grandit_au_survol_garde_sa_taille_de_decodage() {
    // Le survol grandit la pochette image par image : décodée à sa taille de repos, son image reste
    // la même au cache — sinon elle était redemandée à chaque image et clignotait (06/12).
    let rest = px(160.0);
    for side in [160.0, 161.3, 163.9, 164.8] {
        let art = Artwork::new("a", Some("/api/music/artwork/a"), px(side)).decoded_at(rest);
        assert_eq!(art.decode_side(), rest);
    }
    assert_eq!(Artwork::new("b", None, px(64.0)).decode_side(), px(64.0));
}
