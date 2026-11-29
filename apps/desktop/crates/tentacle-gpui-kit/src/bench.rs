//! Les REPÈRES du banc : un élément qu'on veut retrouver depuis le canal de banc (`find`, `click`)
//! dit où il est. Inerte hors d'un banc (aucune sonde posée).
//!
//! ```ignore
//! div().relative().child(bench::probe("login.submit")).child(…)   // l'élément doit être `relative()`
//! ```
//! Les boutons du kit se repèrent seuls, par leur identifiant.
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};

use gpui::{AnyElement, Bounds, IntoElement, Pixels, SharedString, Styled, canvas};

static ENABLED: AtomicBool = AtomicBool::new(false);

thread_local! {
    static MARKS: RefCell<BTreeMap<String, Bounds<Pixels>>> = const { RefCell::new(BTreeMap::new()) };
}

/// Posé par la coquille quand le canal de banc est ouvert.
pub fn enable() {
    ENABLED.store(true, Ordering::Relaxed);
}

pub fn enabled() -> bool {
    ENABLED.load(Ordering::Relaxed)
}

/// Une sonde qui couvre son parent (`relative()`) et dit sa place au banc ; rien hors d'un banc.
pub fn probe(name: impl Into<SharedString>) -> Option<AnyElement> {
    if !enabled() {
        return None;
    }
    let name: SharedString = name.into();
    let sensor = canvas(
        move |bounds, _, _| MARKS.with(|marks| marks.borrow_mut().insert(name.to_string(), bounds)),
        |_, _, _, _| {},
    );
    Some(sensor.absolute().top_0().left_0().size_full().into_any_element())
}

/// Un repère dont on connaît déjà la place (une sonde à soi, qui sert aussi hors d'un banc) ; rien
/// hors d'un banc.
pub fn mark(name: &str, bounds: Bounds<Pixels>) {
    if enabled() {
        MARKS.with(|marks| marks.borrow_mut().insert(name.to_owned(), bounds));
    }
}

/// La place d'un repère, telle que la dernière image l'a posée.
pub fn bounds_of(name: &str) -> Option<Bounds<Pixels>> {
    MARKS.with(|marks| marks.borrow().get(name).copied())
}

/// Les repères dont le nom commence ainsi (tous pour un préfixe vide).
pub fn marks(prefix: &str) -> Vec<(String, Bounds<Pixels>)> {
    MARKS.with(|marks| {
        marks
            .borrow()
            .iter()
            .filter(|(name, _)| name.starts_with(prefix))
            .map(|(n, b)| (n.clone(), *b))
            .collect()
    })
}

/// Ce qui portait ces repères n'est plus à l'écran (un menu refermé) : ils s'en vont.
pub fn forget(prefix: &str) {
    MARKS.with(|marks| marks.borrow_mut().retain(|name, _| !name.starts_with(prefix)));
}

/// Une navigation : les repères de la page quittée s'en vont. Ceux de la BARRE DU HAUT (`nav-…`)
/// restent : elle survit aux pages et ne se redessine pas à chacune.
pub fn clear() {
    MARKS.with(|marks| marks.borrow_mut().retain(|name, _| name.starts_with("nav-")));
}
