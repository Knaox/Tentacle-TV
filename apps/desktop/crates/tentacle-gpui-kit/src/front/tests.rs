use std::time::Duration;

use super::rules::{Course, Presence, Spot};

const VIEW: Spot = (1440.0, 900.0);

/// Un pointeur qui va de `from` à `to` en `ms`, un avis toutes les huit millisecondes ; `slows` : il ralentit en
/// arrivant, comme une main qui vise.
fn course(from: Spot, to: Spot, ms: u64, slows: bool) -> Course {
    let mut course = Course::default();
    for step in 0..=(ms / 8) {
        let t = (step * 8) as f32 / ms as f32;
        let part = if slows { 1.0 - (1.0 - t).powi(3) } else { t };
        let at = (from.0 + (to.0 - from.0) * part, from.1 + (to.1 - from.1) * part);
        course.moved(at, Duration::from_millis(step * 8));
    }
    course
}

#[test]
fn a_hand_that_aims_at_a_poster_has_arrived() {
    assert!(!course((200.0, 200.0), (700.0, 480.0), 480, true).passes(VIEW));
    // Lente, d'un bout à l'autre d'une affiche.
    assert!(!course((600.0, 400.0), (720.0, 420.0), 500, false).passes(VIEW));
    // Une place seule (une fenêtre qui vient de paraître sous la souris).
    let mut still = Course::default();
    still.moved((700.0, 400.0), Duration::ZERO);
    assert!(!still.passes(VIEW));
    assert!(!Course::default().passes(VIEW));
}

#[test]
fn a_hand_on_its_way_to_the_dock_only_passes() {
    // Elle descend sans ralentir et le système ne dit plus rien : le Dock l'a prise au-dessus d'une affiche.
    assert!(course((700.0, 200.0), (690.0, 820.0), 400, false).passes(VIEW));
    // Moins vite, mais droit vers le bas de la fenêtre, tout proche.
    assert!(course((700.0, 700.0), (700.0, 850.0), 400, false).passes(VIEW));
    // La même allure, loin de tout bord : elle se promène.
    assert!(!course((700.0, 300.0), (700.0, 450.0), 400, false).passes(VIEW));
    // Contre un bord, elle attend le Dock caché, même immobile.
    let mut edge = Course::default();
    edge.moved((700.0, 899.0), Duration::ZERO);
    assert!(edge.passes(VIEW));
}

#[test]
fn the_next_slow_move_says_it_stayed() {
    let mut course = course((100.0, 400.0), (900.0, 400.0), 300, false);
    assert!(course.passes(VIEW));
    course.moved((903.0, 401.0), Duration::from_millis(700));
    assert!(!course.passes(VIEW));
}

#[test]
fn back_in_front_nothing_starts_before_a_real_move() {
    let behind = Presence::Here.activated(false);
    assert!(!behind.here());
    // Une fenêtre visible derrière reçoit encore les mouvements : ils ne comptent pas.
    assert_eq!(behind.moved((10.0, 10.0)).moved((400.0, 400.0)), Presence::Behind);
    let back = behind.activated(true);
    assert!(!back.here());
    // Le premier avis dit où elle est, pas qu'elle a bougé ; un tremblement non plus.
    let seen = back.moved((400.0, 400.0));
    assert!(!seen.here() && !seen.moved((401.0, 401.0)).here());
    assert!(seen.moved((409.0, 402.0)).here());
}

#[test]
fn being_told_twice_changes_nothing() {
    assert_eq!(Presence::Here.activated(true), Presence::Here);
    let back = Presence::Behind.activated(true).moved((5.0, 5.0));
    assert_eq!(back.activated(true), back);
}

#[test]
fn a_hand_that_stops_dead_inside_has_chosen() {
    let ms = Duration::from_millis;
    let fast = course((100.0, 400.0), (900.0, 400.0), 304, false);
    assert!(fast.passes(VIEW));
    assert!(
        !fast.until_stopped(ms(344)).is_zero(),
        "quarante millisecondes : on ne sait pas encore"
    );
    assert!(fast.until_stopped(ms(480)).is_zero());
    assert!(fast.stopped_here(VIEW, true));
    // Sortie de la fenêtre, ou sous le Dock : ce n'est pas ici qu'elle s'est arrêtée.
    assert!(!fast.stopped_here(VIEW, false));
    // Contre un bord : elle attend ce qui s'y cache.
    let edge = course((700.0, 200.0), (690.0, 900.0), 304, false);
    assert!(!edge.stopped_here(VIEW, true));
}

/// Une main qui file jusqu'à une affiche et n'y bouge plus ; `leaves` : elle est sortie de la fenêtre.
fn still_passing_after_a_stop(leaves: bool, cx: &mut gpui::TestAppContext) -> bool {
    let entity = cx.update(super::front);
    entity.update(cx, |front, cx| {
        front.born = std::time::Instant::now() - Duration::from_millis(304);
        front.course = course((100.0, 400.0), (900.0, 400.0), 296, false);
        front.moved((905.0, 400.0), VIEW, cx);
        assert!(front.passing());
        front.outside = leaves;
    });
    std::thread::sleep(Duration::from_millis(180));
    cx.executor().advance_clock(Duration::from_millis(200));
    cx.run_until_parked();
    entity.read_with(cx, |front, _| front.passing())
}

#[gpui::test]
fn the_app_learns_that_the_hand_has_stopped_without_another_move(cx: &mut gpui::TestAppContext) {
    assert!(!still_passing_after_a_stop(false, cx));
}

#[gpui::test]
fn a_hand_gone_from_the_window_keeps_passing(cx: &mut gpui::TestAppContext) {
    assert!(still_passing_after_a_stop(true, cx));
}
