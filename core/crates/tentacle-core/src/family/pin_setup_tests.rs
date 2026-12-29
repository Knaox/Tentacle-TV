//! Le pavé où se pose un code : les pas, l'erreur, le retrait.

use super::*;

fn setup(needs_current: bool, removing: bool) -> Setup {
    let mut setup = Setup {
        needs_current,
        ..Setup::default()
    };
    setup.restart(removing);
    setup
}

fn typed(setup: &mut Setup, digits: &str) -> Option<Order> {
    let mut order = None;
    for digit in digits.chars() {
        order = setup.digit(&digit.to_string());
    }
    order
}

fn order(current: Option<&str>, next: Option<&str>) -> Option<Order> {
    Some(Order {
        current: current.map(str::to_owned),
        next: next.map(str::to_owned),
    })
}

#[test]
fn a_first_code_is_typed_twice() {
    let mut pad = setup(false, false);
    assert_eq!(typed(&mut pad, "1234"), None);
    assert_eq!((pad.step, pad.view().count), (PinSetupStep::Again, 0));
    assert_eq!(typed(&mut pad, "1234"), order(None, Some("1234")));
    assert_eq!(pad.view().count, 4);
}

#[test]
fn two_different_codes_start_the_new_one_again() {
    let mut pad = setup(true, false);
    typed(&mut pad, "0000");
    typed(&mut pad, "1234");
    assert_eq!(typed(&mut pad, "1235"), None);
    assert_eq!((pad.step, pad.mismatch, pad.refusals), (PinSetupStep::Next, true, 1));
    typed(&mut pad, "1234");
    assert_eq!(typed(&mut pad, "1234"), order(Some("0000"), Some("1234")));
}

#[test]
fn a_code_is_removed_with_the_current_one_and_the_arrow_goes_back_first() {
    let mut pad = setup(true, true);
    assert!(!pad.back());
    assert!(pad.back());
    pad.restart(true);
    assert_eq!(typed(&mut pad, "4321"), order(Some("4321"), None));
}
