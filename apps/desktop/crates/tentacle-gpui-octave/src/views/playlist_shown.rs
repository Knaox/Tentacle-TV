//! Ce que la page d'une playlist tire de sa réponse, gardé d'un rendu à l'autre : la page se redessine à chaque
//! survol et à chaque image d'un changement de couleurs, sa liste non. Refaire les rangées de la règle, l'ordre du
//! compte et les suggestions de 1 500 titres à chaque rendu coûtait 24 ms.
//!
//! Une valeur se reconnaît à sa `Rc` : même réponse, même liste.
use std::rc::Rc;

use serde_json::Value;
use tentacle_client::EnrichState;

use crate::components::row_drag::Reorder;
use crate::components::track_list::Removable;
use crate::data::enrich;
use crate::data::list_view::{self, Rows};
use crate::data::models::{PlaylistDetail, Track};

/// La playlist entière, dans l'ordre de sa réponse : le compte et la durée de la tête, et ce que lit la règle du tri.
pub struct Whole {
    pub tracks: Rc<[Track]>,
    pub rows: Rows,
    pub duration: f64,
}

/// La liste affichée : l'ordre du compte, les suggestions d'Enrichir à leur place.
pub struct Shown {
    pub tracks: Rc<[Track]>,
    /// Rien n'en est retiré par une recherche ou un filtre.
    pub complete: bool,
    pub reorder: Rc<Reorder>,
    pub removable: Option<Rc<Removable>>,
}

/// Ce dont vient la liste affichée.
#[derive(Clone)]
pub struct Source {
    pub detail: Rc<PlaylistDetail>,
    /// La réponse de la règle ; sans elle, l'ordre de la playlist.
    pub told: Option<Rc<Value>>,
    pub enrich: Option<Rc<EnrichState>>,
}

impl Source {
    fn is(&self, other: &Self) -> bool {
        fn same<T>(a: Option<&Rc<T>>, b: Option<&Rc<T>>) -> bool {
            match (a, b) {
                (Some(a), Some(b)) => Rc::ptr_eq(a, b),
                (None, None) => true,
                _ => false,
            }
        }
        Rc::ptr_eq(&self.detail, &other.detail)
            && same(self.told.as_ref(), other.told.as_ref())
            && same(self.enrich.as_ref(), other.enrich.as_ref())
    }
}

#[derive(Default)]
pub struct Memo {
    whole: Option<(Rc<PlaylistDetail>, Rc<Whole>)>,
    shown: Option<(Source, Rc<Shown>)>,
}

impl Memo {
    pub fn whole(&mut self, detail: &Rc<PlaylistDetail>) -> Rc<Whole> {
        if let Some((of, whole)) = &self.whole
            && Rc::ptr_eq(of, detail)
        {
            return whole.clone();
        }
        let tracks = detail.tracks();
        let whole = Rc::new(Whole {
            duration: tracks.iter().filter_map(|track| track.duration_ms).sum(),
            rows: detail
                .entries
                .iter()
                .map(|entry| list_view::row(&entry.track, Some(&entry.stats)))
                .collect(),
            tracks: tracks.into(),
        });
        self.whole = Some((detail.clone(), whole.clone()));
        whole
    }

    /// `playlist` : son identifiant.
    pub fn shown(&mut self, playlist: &str, source: Source) -> Rc<Shown> {
        if let Some((of, shown)) = &self.shown
            && of.is(&source)
        {
            return shown.clone();
        }
        let shown = Rc::new(arranged(playlist, &source));
        self.shown = Some((source, shown.clone()));
        shown
    }
}

fn arranged(playlist: &str, source: &Source) -> Shown {
    let detail = &source.detail;
    let entries = match &source.told {
        None => detail.entries.clone(),
        Some(told) => {
            let order = list_view::order(told, detail.entries.len());
            order.into_iter().map(|at| detail.entries[at].clone()).collect()
        }
    };
    // Les suggestions d'Enrichir à leur place stable, dans l'ordre AFFICHÉ (la lecture le suit) ; une liste
    // filtrée (recherche, « non écoutés »…) n'en montre pas.
    let entries = match &source.enrich {
        Some(state) if entries.len() == detail.entries.len() => enrich::interleave(playlist, entries, state),
        _ => entries,
    };
    let ids = || entries.iter().map(|entry| entry.entry_id.clone()).collect();
    Shown {
        tracks: entries.iter().map(|entry| entry.track.clone()).collect(),
        complete: entries.len() >= detail.entries.len(),
        reorder: Rc::new(Reorder {
            playlist: playlist.to_owned(),
            entries: ids(),
            keys: entries.iter().map(|entry| entry.track.key.clone()).collect(),
            writes_jellyfin: detail.playlist.editable && !detail.playlist.shared(),
        }),
        removable: detail.playlist.editable.then(|| {
            Rc::new(Removable {
                playlist: playlist.to_owned(),
                name: detail.playlist.name.clone(),
                entries: ids(),
            })
        }),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn playlist() -> Rc<PlaylistDetail> {
        let entry = |key: &str| {
            json!({ "entryId": format!("e-{key}"),
                "track": { "key": key, "title": key, "durationMs": 1000.0, "availability": "library" } })
        };
        let raw = json!({ "jellyfinId": "p", "name": "P", "editable": true,
            "entries": [entry("a"), entry("b"), entry("c")] });
        Rc::new(PlaylistDetail::from_value(&raw).expect("une playlist"))
    }

    fn keys(shown: &Shown) -> Vec<&str> {
        shown.tracks.iter().map(|track| track.key.as_str()).collect()
    }

    #[test]
    fn the_list_follows_the_order_of_the_account_and_its_entries_with_it() {
        let detail = playlist();
        let source = |order: Option<Value>| Source {
            detail: detail.clone(),
            told: order.map(|order| Rc::new(json!({ "order": order }))),
            enrich: None,
        };
        let mut memo = Memo::default();
        assert_eq!(keys(&memo.shown("p", source(None))), ["a", "b", "c"]);
        let shown = memo.shown("p", source(Some(json!([2, 0, 1]))));
        assert_eq!(keys(&shown), ["c", "a", "b"]);
        assert_eq!(shown.reorder.entries, ["e-c", "e-a", "e-b"]);
        assert!(shown.complete);
        // Une recherche : ce qu'elle garde, et un rang d'avant qui dépasse ne compte pas.
        let shown = memo.shown("p", source(Some(json!([1, 9]))));
        assert_eq!(keys(&shown), ["b"]);
        assert!(!shown.complete);
    }

    #[test]
    fn nothing_is_done_again_while_the_answers_are_the_same() {
        let (detail, told) = (playlist(), Rc::new(json!({ "order": [0, 1, 2] })));
        let source = Source {
            detail: detail.clone(),
            told: Some(told),
            enrich: None,
        };
        let mut memo = Memo::default();
        let (whole, shown) = (memo.whole(&detail), memo.shown("p", source.clone()));
        assert_eq!((whole.rows.len(), whole.duration), (3, 3000.0));
        assert!(Rc::ptr_eq(&whole, &memo.whole(&detail)));
        assert!(Rc::ptr_eq(&shown, &memo.shown("p", source.clone())));
        // La playlist relue : tout se refait, même si elle dit la même chose.
        let again = playlist();
        assert!(!Rc::ptr_eq(&whole, &memo.whole(&again)));
        let source = Source {
            detail: again,
            ..source
        };
        assert!(!Rc::ptr_eq(&shown, &memo.shown("p", source)));
    }
}
