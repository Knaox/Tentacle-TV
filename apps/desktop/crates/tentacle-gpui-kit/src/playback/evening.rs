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

/// Un titre de la soirée, ce qu'il faut pour l'annoncer et l'ouvrir.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EveningTitle {
    /// Ce qui se LIT : le film, ou l'épisode à reprendre d'une série.
    pub item_id: String,
    pub name: String,
    /// Le nom de la série d'un épisode.
    pub series: Option<String>,
    /// Son décor (16:9), sinon son affiche.
    pub image: Option<String>,
}

static EVENING: Mutex<Vec<EveningTitle>> = Mutex::new(Vec::new());

/// Pose la soirée ; elle remplace la précédente.
pub fn start(titles: Vec<EveningTitle>) {
    *EVENING.lock().unwrap_or_else(PoisonError::into_inner) = titles;
}

/// Le compte change, ou l'on n'en veut plus.
pub fn stop() {
    start(Vec::new());
}

/// Ce qui suit ce titre dans la soirée ; `None` : il n'en est pas, ou c'est le dernier.
pub fn after(item_id: &str) -> Option<EveningTitle> {
    neighbour(item_id, 1)
}

/// Ce qui le précède.
pub fn before(item_id: &str) -> Option<EveningTitle> {
    neighbour(item_id, -1)
}

fn neighbour(item_id: &str, step: isize) -> Option<EveningTitle> {
    let evening = EVENING.lock().unwrap_or_else(PoisonError::into_inner);
    let at = evening.iter().position(|title| title.item_id == item_id)?;
    evening.get(at.checked_add_signed(step)?).cloned()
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
