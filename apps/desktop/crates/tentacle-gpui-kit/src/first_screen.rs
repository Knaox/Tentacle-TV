//! LA PORTE DU PREMIER ÉCRAN : ce que l'app DIT à l'ouverture pendant qu'elle se joue. Le poulpe n'appuie sur lecture
//! qu'une fois le vrai premier écran là ; ce qui s'ouvre d'office au lancement (nouveautés, code PIN conseillé, photo)
//! attend qu'on y soit. Les zones ne connaissent pas l'ouverture, ni l'ouverture les zones : elles se parlent ici.
//! La règle qui en tire « attendre, partir » est à la coquille (`opening/arrival.rs`).
use std::cell::{Cell, RefCell};

use gpui::App;

type Landed = fn(&mut App);

thread_local! {
    static PLAYS: Cell<bool> = const { Cell::new(false) };
    static READY: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
    static DOUBTS: RefCell<Vec<fn() -> bool>> = const { RefCell::new(Vec::new()) };
    static LANDED: RefCell<Vec<Landed>> = const { RefCell::new(Vec::new()) };
}

/// Une page qui charge est montrée d'un bloc (ou dit qu'elle n'y arrivera pas) : on peut y entrer. Son chemin.
pub fn report_ready(path: &'static str) {
    READY.with_borrow_mut(|ready| {
        if !ready.contains(&path) {
            ready.push(path);
        }
    });
}

pub fn is_ready(path: &str) -> bool {
    READY.with_borrow(|ready| ready.contains(&path))
}

/// Une autre page peut encore prendre la place de celle-ci tant que `unsettled` répond oui.
pub fn doubt_while(unsettled: fn() -> bool) {
    DOUBTS.with_borrow_mut(|doubts| doubts.push(unsettled));
}

pub fn in_doubt() -> bool {
    DOUBTS.with_borrow(|doubts| doubts.iter().any(|unsettled| unsettled()))
}

/// L'ouverture se joue : ce qui s'ouvre d'office attend.
pub fn opening_plays() -> bool {
    PLAYS.get()
}

/// Ce qui attendait l'arrivée se repose sa question.
pub fn on_landed(ask_again: Landed) {
    LANDED.with_borrow_mut(|landed| landed.push(ask_again));
}

/// La coquille : l'ouverture commence.
pub fn opening_starts() {
    PLAYS.set(true);
}

/// La coquille : on y est.
pub fn opening_lands(cx: &mut App) {
    if PLAYS.replace(false) {
        cx.defer(|cx| {
            for ask_again in LANDED.with_borrow(Clone::clone) {
                ask_again(cx);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_is_ready_once_and_for_all_and_a_doubt_lasts_as_long_as_it_says() {
        thread_local!(static OPEN: Cell<bool> = const { Cell::new(true) });
        assert!(!is_ready("/"));
        report_ready("/");
        report_ready("/");
        assert!(is_ready("/") && !is_ready("/who-is-watching"));
        assert!(!in_doubt());
        doubt_while(|| OPEN.get());
        assert!(in_doubt());
        OPEN.set(false);
        assert!(!in_doubt());
    }
}
