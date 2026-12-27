//! LA SOIRÉE : des titres choisis à lire à la suite (« Lancer la soirée », Ma liste). La zone qui la lance
//! la pose ici, le lecteur la suit : le titre d'après y prend la place de l'épisode suivant.
//!
//! ```ignore
//! evening::start(titles);                 // Ma liste, puis `/watch/<le premier>`
//! evening::after(&item_id)                // le lecteur : ce qui suit CE titre, s'il est de la soirée
//! ```
//! Un titre ouvert hors de la soirée ne la suit pas, et ne l'arrête pas : y revenir la reprend. Rien n'est
//! gardé d'un lancement à l'autre.
use std::sync::{Mutex, PoisonError};

use tentacle_client::wall::evening::Evening;
pub use tentacle_client::wall::evening::EveningTitle;

/// Ici, dans la mémoire de l'app : le lecteur la lit pendant le dessin. La règle est au moteur (`library::wall::evening`).
static EVENING: Mutex<Evening> = Mutex::new(Evening::none());

/// Pose la soirée ; elle remplace la précédente.
pub fn start(titles: Vec<EveningTitle>) {
    *EVENING.lock().unwrap_or_else(PoisonError::into_inner) = Evening(titles);
}

/// Le compte change, ou l'on n'en veut plus.
pub fn stop() {
    start(Vec::new());
}

/// Ce qui suit ce titre dans la soirée ; `None` : il n'en est pas, ou c'est le dernier.
pub fn after(item_id: &str) -> Option<EveningTitle> {
    EVENING.lock().unwrap_or_else(PoisonError::into_inner).after(item_id)
}

/// Ce qui le précède.
pub fn before(item_id: &str) -> Option<EveningTitle> {
    EVENING.lock().unwrap_or_else(PoisonError::into_inner).before(item_id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_evening_goes_from_title_to_title_and_ends() {
        let title = |id: &str| EveningTitle {
            item_id: id.to_owned(),
            ..EveningTitle::default()
        };
        start(vec![title("a"), title("b")]);
        assert_eq!(after("a"), Some(title("b")));
        assert_eq!(after("b"), None);
        assert_eq!(before("b"), Some(title("a")));
        assert_eq!(before("a"), None);
        // Un titre ouvert par ailleurs n'a pas de suite.
        assert_eq!(after("z"), None);
        stop();
        assert_eq!(after("a"), None);
    }
}
