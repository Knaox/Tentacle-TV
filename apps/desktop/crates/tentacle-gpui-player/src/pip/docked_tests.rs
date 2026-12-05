//! Essais de `docked.rs` : la place libre (macOS), la place au bord le plus proche (Linux).
use super::*;

const ZONE: Box2 = Box2 {
    x: 0.0,
    y: 40.0,
    width: 1440.0,
    height: 860.0,
};
const CARD: (f64, f64) = (516.0, 306.0);

#[test]
fn the_default_spot_is_the_bottom_right_corner() {
    let at = origin(&ZONE, CARD, 10.0, Spot::default());
    assert_eq!(at, (1440.0 - 516.0 - 10.0, 40.0 + 860.0 - 306.0 - 10.0));
    assert_eq!(held(Spot::default()), (true, true));
}

#[test]
fn the_card_never_leaves_the_zone() {
    assert_eq!(clamp(&ZONE, CARD, 10.0, (-300.0, -300.0)), (10.0, 50.0));
    assert_eq!(clamp(&ZONE, CARD, 10.0, (5000.0, 5000.0)), (914.0, 584.0));
    assert_eq!(clamp(&ZONE, CARD, 10.0, (400.4, 300.6)), (400.0, 301.0));
    // Zone plus petite que la carte : collée au départ, jamais une place négative.
    let tiny = Box2 {
        width: 300.0,
        height: 200.0,
        ..ZONE
    };
    assert_eq!(clamp(&tiny, CARD, 10.0, (120.0, 500.0)), (10.0, 50.0));
}

#[test]
fn a_spot_survives_a_window_resize() {
    let spot = spot_of(&ZONE, CARD, 10.0, (462.0, 50.0), Spot::default());
    assert!((spot.x - 0.5).abs() < 0.01 && spot.y == 0.0, "{spot:?}");
    // Fenêtre deux fois plus large : la carte reste au milieu de sa course, en haut.
    let wide = Box2 { width: 2880.0, ..ZONE };
    let (x, y) = origin(&wide, CARD, 10.0, spot);
    assert!((x - (10.0 + (2880.0 - 516.0 - 20.0) / 2.0)).abs() <= 1.0 && y == 50.0);
    // Dans un coin, elle y reste.
    let corner = spot_of(&ZONE, CARD, 10.0, (914.0, 584.0), Spot::default());
    assert_eq!(origin(&wide, CARD, 10.0, corner), (2880.0 - 516.0 - 10.0, 584.0));
}

#[test]
fn resizing_keeps_the_held_corner_still() {
    let before = Box2 {
        x: 914.0,
        y: 584.0,
        width: 516.0,
        height: 306.0,
    };
    let grown = resized(&ZONE, &before, (676.0, 396.0), 10.0, (true, true));
    assert_eq!((grown.x + grown.width, grown.y + grown.height), (1430.0, 890.0));
    let left = Box2 {
        x: 10.0,
        y: 50.0,
        ..before
    };
    let grown = resized(&ZONE, &left, (676.0, 396.0), 10.0, (false, false));
    assert_eq!((grown.x, grown.y), (10.0, 50.0));
}

#[test]
fn the_bezel_stops_24_points_from_the_edge() {
    // Linux : ombre 14 ; macOS : ombre 4 ; une ombre plus large que la marge : collée au bord.
    assert_eq!(margin_for(14.0), 10.0);
    assert_eq!(margin_for(4.0), 20.0);
    assert_eq!(margin_for(40.0), 0.0);
}

#[test]
fn the_spot_is_stored_and_read_back() {
    let spot = Spot { x: 0.25, y: 1.0 };
    assert_eq!(stored(spot), "0.2500,1.0000");
    assert_eq!(parse(Some("0.2500,1.0000")), Some(spot));
    for bad in [None, Some(""), Some("0.5"), Some("a,b"), Some("1.5,0"), Some("NaN,0")] {
        assert_eq!(parse(bad), None, "{bad:?}");
    }
}

// Linux : la place au bord le plus proche (`docked_place.rs`).

const M: f64 = 10.0;

/// La carte posée à la place que dit son coin `at` dans `ZONE`, reposée dans `zone`.
fn moved(at: (f64, f64), zone: &Box2) -> (f64, f64) {
    origin_at(zone, CARD, M, place_of(&ZONE, CARD, M, at))
}

#[test]
fn the_card_stays_exactly_where_it_is_dropped() {
    // Partout dans la zone, jamais un aimant : la place relue est le point lâché.
    for at in [
        (10.0, 50.0),
        (914.0, 584.0),
        (400.0, 300.0),
        (11.0, 583.0),
        (457.0, 317.0),
        (913.0, 51.0),
    ] {
        assert_eq!(moved(at, &ZONE), at, "{at:?}");
    }
    // Lâchée au-delà d'un bord, elle reste contre lui (la main est gardée dans la zone).
    let at = clamp(&ZONE, CARD, M, (5000.0, -300.0));
    assert_eq!(moved(at, &ZONE), (914.0, 50.0));
}

#[test]
fn the_card_follows_its_nearest_edge_when_the_window_changes() {
    // Près de la gauche et du haut : elle ne bouge pas quand la fenêtre rapetisse par la droite.
    let narrow = Box2 { width: 1100.0, ..ZONE };
    assert_eq!(moved((200.0, 120.0), &narrow), (200.0, 120.0));
    // Près de la droite et du bas : elle garde son écart à ces bords (plein écran compris).
    let full = Box2 {
        x: 0.0,
        y: 0.0,
        width: 3840.0,
        height: 2160.0,
    };
    let (x, y) = moved((880.0, 560.0), &full);
    assert_eq!((3840.0 - M - CARD.0 - x, 2160.0 - M - CARD.1 - y), (34.0, 24.0));
    // Le coin par défaut reste le coin.
    let corner = origin_at(&full, CARD, M, Place::default());
    assert_eq!(corner, (3840.0 - M - CARD.0, 2160.0 - M - CARD.1));
}

#[test]
fn a_window_too_small_pushes_the_card_and_gives_it_back() {
    let place = place_of(&ZONE, CARD, M, (300.0, 100.0));
    let small = Box2 {
        width: 700.0,
        height: 400.0,
        ..ZONE
    };
    let (x, y) = origin_at(&small, CARD, M, place);
    // Dans la zone, entièrement.
    assert!(x >= M && x + CARD.0 <= small.width - M, "{x}");
    assert!(y >= small.y + M && y + CARD.1 <= small.y + small.height - M, "{y}");
    // La fenêtre regrandie : la carte retrouve sa place (la place retenue n'a pas changé).
    assert_eq!(origin_at(&ZONE, CARD, M, place), (300.0, 100.0));
}

#[test]
fn growing_keeps_the_held_corner_and_the_place() {
    let before = Box2 {
        x: 700.0,
        y: 500.0,
        width: CARD.0,
        height: CARD.1,
    };
    let place = place_of(&ZONE, CARD, M, (before.x, before.y));
    assert_eq!(place.held(), (true, true));
    let grown = resized(&ZONE, &before, (676.0, 396.0), M, place.held());
    let after = place_of(&ZONE, (grown.width, grown.height), M, (grown.x, grown.y));
    assert_eq!(after, place, "le coin tenu n'a pas bougé : {grown:?}");
}

#[test]
fn the_card_never_outgrows_the_page() {
    assert_eq!(fit((1000.0, 800.0), (640.0, 360.0)), (640.0, 360.0));
    let (w, h) = fit((300.0, 120.0), (256.0, 144.0));
    assert!(
        w <= 300.0 && h <= 120.0 && (w / h - 256.0 / 144.0).abs() < 0.02,
        "{w}×{h}"
    );
    assert_eq!(fit((0.0, -5.0), (256.0, 144.0)), (1.0, 1.0));
}

#[test]
fn the_place_is_stored_and_read_back() {
    let place = Place {
        x: Edge { end: false, gap: 24.0 },
        y: Edge { end: true, gap: 0.0 },
    };
    assert_eq!(place::stored(place), "l24,b0");
    assert_eq!(place::parse(Some("l24,b0")), Some(place));
    assert_eq!(place::parse(Some(" r3 , t120 ")).map(|p| p.held()), Some((true, false)));
    for bad in [
        None,
        Some(""),
        Some("r3"),
        Some("x3,b0"),
        Some("r-3,b0"),
        Some("rNaN,b0"),
        Some("t3,r3"),
    ] {
        assert_eq!(place::parse(bad), None, "{bad:?}");
    }
}
