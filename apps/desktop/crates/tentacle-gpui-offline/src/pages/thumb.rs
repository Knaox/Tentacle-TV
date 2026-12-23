//! L'IMAGE d'un titre gardé, lue sur le disque (`meta/<id>/`) : son adresse `file://`, que la boîte
//! d'image et le ruban du kit savent lire. Les à-côtés d'un transfert arrivent APRÈS le média : une image
//! absente se recherche encore, sans relire le disque à chaque rendu.
use std::cell::RefCell;
use std::collections::HashMap;
use std::time::{Duration, Instant};

use crate::catalog::data;

const RETRY: Duration = Duration::from_secs(5);

/// Quelle image.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Art {
    /// L'affiche d'un film.
    Poster,
    /// Celle de la série d'un épisode.
    Series,
    /// L'image 16:9 d'un épisode.
    Still,
}

/// Une image cherchée : son adresse, et quand.
type Found = (Option<String>, Instant);

thread_local! {
    static KNOWN: RefCell<HashMap<(String, Art), Found>> = RefCell::default();
}

pub fn art(item_id: &str, art: Art) -> Option<String> {
    let key = (item_id.to_owned(), art);
    let known = KNOWN.with_borrow(|known| known.get(&key).cloned());
    if let Some((url, at)) = known
        && (url.is_some() || at.elapsed() < RETRY)
    {
        return url;
    }
    let url = match art {
        Art::Poster => data::art(item_id, &["primary.jpg", "backdrop.jpg"]),
        Art::Series => data::series_poster(item_id),
        Art::Still => data::art(item_id, &["primary.jpg", "backdrop.jpg"]),
    };
    KNOWN.with_borrow_mut(|known| known.insert(key, (url.clone(), Instant::now())));
    url
}

/// Un titre retiré : son image n'est plus là.
pub fn forget() {
    KNOWN.with_borrow_mut(HashMap::clear);
}
