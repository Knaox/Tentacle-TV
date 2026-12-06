//! Les essais de la place de la carte PiP dans la page (`inpage.rs`).
use super::*;

const ZONE: Box2 = Box2 {
    x: 0.0,
    y: 0.0,
    width: 1600.0,
    height: 900.0,
};

#[test]
fn a_new_card_sits_bottom_right_inside_the_page() {
    let frame = PipFrame::of_platform();
    let card = card_box(&ZONE, frame, 448.0, 16.0 / 9.0, None);
    let margin = super::super::docked::margin();
    assert!((card.x + card.width - (ZONE.width - margin)).abs() < 1.0, "{card:?}");
    assert!((card.y + card.height - (ZONE.height - margin)).abs() < 1.0, "{card:?}");
    assert!((card.width - 2.0 * frame.inset() - 448.0).abs() < 1e-6);
}

#[test]
fn a_card_lands_where_it_is_dropped_but_never_outside_the_page() {
    let frame = PipFrame::of_platform();
    let dropped = card_box(&ZONE, frame, 448.0, 16.0 / 9.0, Some((300.0, 200.0)));
    assert_eq!((dropped.x, dropped.y), (300.0, 200.0));
    for at in [(-500.0, -500.0), (5000.0, 5000.0), (5000.0, -10.0)] {
        let card = card_box(&ZONE, frame, 448.0, 16.0 / 9.0, Some(at));
        assert!(card.x >= ZONE.x && card.y >= ZONE.y, "{card:?}");
        assert!(
            card.x + card.width <= ZONE.width && card.y + card.height <= ZONE.height,
            "{card:?}"
        );
    }
}

#[test]
fn a_card_stays_within_its_share_of_the_window_and_keeps_its_ratio() {
    let frame = PipFrame::of_platform();
    let huge = card_box(&ZONE, frame, 5000.0, 16.0 / 9.0, None);
    let picture = (huge.width - 2.0 * frame.inset(), huge.height - 2.0 * frame.inset());
    assert!(picture.0 <= ZONE.width * MAX_SHARE + 1e-6, "{picture:?}");
    assert!((picture.0 / picture.1 - 16.0 / 9.0).abs() < 1e-6);
    let tiny = card_box(&ZONE, frame, 10.0, 16.0 / 9.0, None);
    assert!((tiny.width - 2.0 * frame.inset() - MIN_VIDEO_WIDTH).abs() < 1e-6);
}

#[test]
fn the_wheel_grows_the_card_from_its_nearest_corner_and_stops_at_its_share() {
    let frame = PipFrame::of_platform();
    let aspect = 16.0 / 9.0;
    // En bas à droite : le coin bas-droit ne bouge pas (au point près : la place s'arrondit).
    let corner = card_box(&ZONE, frame, 448.0, aspect, None);
    let (width, at) = grown(&ZONE, frame, aspect, 448.0, (corner.x, corner.y), 1.1);
    let after = card_box(&ZONE, frame, width, aspect, Some(at));
    assert!(
        (after.x + after.width - (corner.x + corner.width)).abs() <= 1.0,
        "{after:?}"
    );
    assert!(
        (after.y + after.height - (corner.y + corner.height)).abs() <= 1.0,
        "{after:?}"
    );
    assert!(after.width > corner.width);
    // En haut à gauche : le coin haut-gauche ne bouge pas.
    let (_, at) = grown(&ZONE, frame, aspect, 448.0, (100.0, 80.0), 1.1);
    assert_eq!(at, (100.0, 80.0));
    // Au plafond, la largeur retenue est le plafond : un cran vers le bas la réduit tout de suite.
    let (most, _) = grown(&ZONE, frame, aspect, 5000.0, (100.0, 80.0), 1.1);
    assert!((most - ZONE.width * MAX_SHARE).abs() < 1e-6, "{most}");
    let (less, _) = grown(&ZONE, frame, aspect, most, (100.0, 80.0), 1.0 / 1.1);
    assert!(less < most);
}
