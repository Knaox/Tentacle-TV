use std::time::{Duration, Instant};

use super::*;
use crate::player::energy::{Drive, NEUTRAL};

#[test]
fn la_derive_boucle_sans_couture() {
    for band in BANDS {
        // Un tiers du dessin vaut un nombre entier de périodes : glisser d'un tiers retombe sur le même tracé.
        assert_eq!((VIEW_WIDTH / 3.0) % band.period, 0.0, "{band:?}");
        let (start, end) = (band.drift(0.0), band.drift(band.drift_s - 0.001));
        if band.rightward {
            assert!((start + 600.0).abs() < 0.01 && end > -0.1);
        } else {
            assert!(start == 0.0 && (end + 600.0).abs() < 0.1);
        }
        assert!((band.drift(band.drift_s) - band.drift(0.0)).abs() < 0.01);
    }
}

#[test]
fn le_soulevement_va_et_revient() {
    let front = BANDS[2];
    assert_eq!(front.bob(0.0), 0.0);
    assert!((front.bob(11.0) + 9.6).abs() < 1e-4, "au sommet après une durée");
    assert!(front.bob(22.0).abs() < 1e-4, "revenu après deux");
    // Une bande partie en avance n'est pas au repos à l'instant zéro.
    assert!(BANDS[0].bob(0.0) < -1.0);
}

#[test]
fn un_reflet_joue_entre_ses_deux_etats() {
    let light = LIGHTS[0];
    let rest = light.shimmer(0.0);
    assert!((rest.opacity - 0.5).abs() < 1e-6);
    assert!((rest.width - 0.46 * 0.94).abs() < 1e-6);
    let far = light.shimmer(18.0);
    assert!((far.opacity - 1.0).abs() < 1e-6 && (far.width - 0.46 * 1.12).abs() < 1e-6);
    assert!(far.left > rest.left - 0.05 && far.top > rest.top - 0.05);
    assert_eq!(light.shimmer(36.0), rest);
}

#[test]
fn la_mer_avance_par_pas_et_se_fige_en_pause() {
    let start = Instant::now();
    let mut clock = Clock::default();
    assert!(!clock.advance(start, true, NEUTRAL), "la première image pose l'heure");
    assert!(
        !clock.advance(start + Duration::from_millis(30), true, NEUTRAL),
        "pas encore un pas"
    );
    assert!(clock.advance(start + Duration::from_millis(70), true, NEUTRAL));
    assert!((clock.t - FRAME.as_secs_f64()).abs() < 1e-9);
    // En pause : figée, et sans rattrapage à la reprise.
    let frozen = clock.t;
    assert!(!clock.advance(start + Duration::from_secs(5), false, NEUTRAL));
    assert!(!clock.advance(start + Duration::from_secs(6), true, NEUTRAL));
    assert_eq!(clock.t, frozen);
    // La musique s'emballe : la mer va plus vite, ses crêtes montent en trois pas.
    let fast = Drive {
        rate: 2.0,
        amplitude: 1.5,
    };
    assert!(clock.advance(start + Duration::from_millis(6_070), true, fast));
    assert!((clock.t - frozen - 2.0 * FRAME.as_secs_f64()).abs() < 1e-9);
    assert!(clock.amplitude > 1.1 && clock.amplitude < 1.5);
}

#[test]
fn une_fenetre_restee_cachee_ne_rattrape_pas() {
    let start = Instant::now();
    let mut clock = Clock::default();
    clock.advance(start, true, NEUTRAL);
    clock.advance(start + Duration::from_secs(60), true, NEUTRAL);
    assert!(clock.t <= 4.0 * FRAME.as_secs_f64() + 1e-9);
}
