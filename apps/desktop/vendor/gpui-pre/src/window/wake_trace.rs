//! TENTACLE (retouche n° 10) — banc : QUI réveille, et quelles vues portées se reconstruisent. Une page qui défile doit
//! se rejouer ; quand elle se refait à chaque image, ce relevé nomme la ligne de code qui le demande. Éteint d'office :
//! un booléen lu à chaque réveil.
use std::collections::BTreeMap;
use std::panic::Location;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

static ON: AtomicBool = AtomicBool::new(false);
static SEEN: Mutex<BTreeMap<String, usize>> = Mutex::new(BTreeMap::new());

/// Allume le relevé (et l'oublie de ce qu'il savait), ou l'éteint.
pub fn set_wake_trace(on: bool) {
    if on && let Ok(mut seen) = SEEN.lock() {
        seen.clear();
    }
    ON.store(on, Ordering::Relaxed);
}

/// Ce qui a été relevé : la cause (`notify`, `frame`, `refresh` et sa ligne ; `rebuilt` et sa raison), le plus fréquent
/// d'abord.
pub fn wake_trace() -> Vec<(String, usize)> {
    let mut seen: Vec<_> = SEEN.lock().map(|seen| seen.clone()).unwrap_or_default().into_iter().collect();
    seen.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
    seen
}

fn count(cause: String) {
    if let Ok(mut seen) = SEEN.lock() {
        *seen.entry(cause).or_default() += 1;
    }
}

/// Ce code demande une image ou réveille une vue.
#[inline]
pub(crate) fn woken(how: &str, by: &Location<'_>) {
    if ON.load(Ordering::Relaxed) {
        // Le nom du fichier depuis sa crate : le reste du chemin est celui du poste.
        let file = by.file().rsplit_once("crates/").map_or(by.file(), |(_, file)| file);
        count(format!("{how} {file}:{}", by.line()));
    }
}

/// Une vue portée se reconstruit, pour cette raison.
#[inline]
pub(crate) fn rebuilt(why: &str) {
    if ON.load(Ordering::Relaxed) {
        count(format!("rebuilt {why}"));
    }
}
