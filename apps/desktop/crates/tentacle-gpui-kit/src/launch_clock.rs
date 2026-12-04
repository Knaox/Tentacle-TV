//! L'HORLOGE DU LANCEMENT (L-7, vague 4L) : chaque jalon du démarrage, une fois, en millisecondes depuis le
//! début du processus — au journal (`[démarrage] … : N ms`, niveau `info`) et au canal de banc
//! (`state.launch`). Rien d'autre que des durées : ni adresse, ni identifiant.
use std::cell::RefCell;
use std::sync::OnceLock;
use std::time::Instant;

static START: OnceLock<Instant> = OnceLock::new();

thread_local! {
    /// Les jalons déjà relevés (le fil de l'interface : tous les jalons y passent), dans l'ordre.
    static MARKS: RefCell<Vec<(&'static str, u64)>> = const { RefCell::new(Vec::new()) };
}

/// Le début du processus : à appeler en tête de `main`.
pub fn begin() {
    START.get_or_init(Instant::now);
}

/// Un jalon, relevé la PREMIÈRE fois seulement (les suivantes ne disent rien).
pub fn mark(what: &'static str) {
    let Some(start) = START.get() else { return };
    let ms = start.elapsed().as_millis() as u64;
    let first = MARKS.with_borrow_mut(|marks| {
        if marks.iter().any(|(name, _)| *name == what) {
            return false;
        }
        marks.push((what, ms));
        true
    });
    if first {
        log::info!("[démarrage] {what} : {ms} ms");
    }
}

/// Les jalons relevés jusqu'ici (banc).
pub fn marks() -> Vec<(&'static str, u64)> {
    MARKS.with_borrow(Clone::clone)
}
