//! LE SECOND APPUI d'un double-clic : le premier a ouvert la page, le second était pour la carte. La page d'arrivée est
//! là tout de suite ; sans ceci, il tomberait sur ce qui a pris la place de la carte — « Lire », parfois.
use std::cell::Cell;
use std::time::{Duration, Instant};

use gpui::MouseDownEvent;
use tentacle_gpui_kit::page;

/// Au-delà, macOS lui-même ne compte plus un double-clic.
const PAIR: Duration = Duration::from_millis(500);

thread_local! {
    static OPENED: Cell<Option<Instant>> = const { Cell::new(None) };
}

/// Une page vient de s'ouvrir. Un retour n'en est pas une : deux appuis sur « Retour » remontent de deux pages.
pub(crate) fn opened(back: bool) {
    OPENED.set((!back).then(Instant::now));
}

/// Cet appui est-il le second d'une paire dont le premier a ouvert la page ? La colonne, à gauche de la page, n'est
/// pas concernée : sa ligne n'a pas bougé.
pub(crate) fn spent(event: &MouseDownEvent) -> bool {
    let after = OPENED.get().map(|at| at.elapsed());
    second(event.click_count, after, event.position.x >= page::place().left)
}

fn second(count: usize, after: Option<Duration>, in_page: bool) -> bool {
    count > 1 && in_page && after.is_some_and(|after| after < PAIR)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_second_press_on_a_page_just_opened_is_spent() {
        let just = Some(Duration::from_millis(120));
        assert!(second(2, just, true));
        assert!(!second(1, just, true), "un appui neuf compte toujours");
        assert!(!second(2, just, false), "la colonne n'a pas bougé");
        assert!(!second(2, Some(Duration::from_secs(1)), true));
        assert!(!second(2, None, true), "la page était déjà là, ou c'est un retour");
    }
}
