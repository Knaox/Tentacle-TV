//! MA LISTE ET J'AIME d'un titre hors bibliothèque : ce que le compte a posé, lu une fois du serveur et relu quand une
//! liste bouge ; et le geste d'ici — il se voit dans l'image du clic, le serveur l'écrit, un refus le rend.
//!
//! Des clics rapides ne se croisent pas : une écriture à la fois par marque, et la dernière volonté gagne.
use std::collections::{HashMap, HashSet};

use gpui::App;
use tentacle_client::{AbsentFace, MarkKind};
use tentacle_gpui_kit::engine;

use super::ask;
use super::store::{TitleStore, told_everywhere};

/// L'indice d'une marque : Ma liste, J'aime.
fn slot(kind: MarkKind) -> usize {
    usize::from(kind == MarkKind::Like)
}

/// Une marque d'un titre.
type Mark = (String, usize);

#[derive(Default)]
pub(super) struct Marks {
    /// `[Ma liste, J'aime]`, tels que le serveur les a dits ; `None` : pas encore.
    told: Option<[HashSet<String>; 2]>,
    /// Ce qu'on veut, tant que le serveur ne l'a pas pris.
    wanted: HashMap<Mark, bool>,
    /// Les écritures en chemin.
    flying: HashSet<Mark>,
}

impl Marks {
    fn is_on(&self, key: &str, slot: usize) -> bool {
        let told = || self.told.as_ref().is_some_and(|told| told[slot].contains(key));
        let wanted = self.wanted.get(&(key.to_owned(), slot));
        wanted.copied().unwrap_or_else(told)
    }

    /// Un clic : le nouvel état, et s'il faut écrire (rien n'est déjà en chemin). PUR.
    fn click(&mut self, key: &str, slot: usize) -> (bool, bool) {
        let on = !self.is_on(key, slot);
        let mark = (key.to_owned(), slot);
        self.wanted.insert(mark.clone(), on);
        (on, self.flying.insert(mark))
    }

    /// Le serveur a répondu à l'écriture `sent` : ce qu'il tient. Rend ce qu'il faut encore écrire, si l'on a changé
    /// d'avis entre-temps. Un refus (`None`) rend l'état d'avant. PUR.
    fn landed(&mut self, key: &str, slot: usize, sent: bool, held: Option<bool>) -> Option<bool> {
        let mark = (key.to_owned(), slot);
        if let Some(on) = held {
            let told = &mut self.told.get_or_insert_default()[slot];
            if on {
                told.insert(key.to_owned());
            } else {
                told.remove(key);
            }
        }
        let next = self
            .wanted
            .get(&mark)
            .copied()
            .filter(|wanted| held.is_some() && *wanted != sent);
        if next.is_none() {
            self.wanted.remove(&mark);
            self.flying.remove(&mark);
        }
        next
    }
}

/// `[Ma liste, J'aime]` d'un titre.
pub fn marks(key: &str, cx: &App) -> [bool; 2] {
    let store = cx.try_global::<TitleStore>();
    store.map_or([false; 2], |store| [0, 1].map(|slot| store.marks.is_on(key, slot)))
}

/// Lit ce que le compte a posé, partout ailleurs aussi.
pub(super) fn learn(cx: &mut App) {
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let Some(told) = ask::marks(&client).await else {
            return;
        };
        let told = [told.watchlist, told.likes].map(|keys| keys.into_iter().collect::<HashSet<_>>());
        cx.update(|cx| {
            // Rien de neuf : aucune page ne se redessine.
            let known = cx
                .try_global::<TitleStore>()
                .and_then(|store| store.marks.told.as_ref());
            if known != Some(&told) {
                cx.default_global::<TitleStore>().marks.told = Some(told);
                told_everywhere(cx);
            }
        });
    })
    .detach();
}

/// Bascule Ma liste ou J'aime de ce titre.
pub fn toggle(face: AbsentFace, kind: MarkKind, cx: &mut App) {
    let (on, free) = cx.default_global::<TitleStore>().marks.click(&face.key, slot(kind));
    told_everywhere(cx);
    if free {
        write(face, kind, on, cx);
    }
}

fn write(face: AbsentFace, kind: MarkKind, on: bool, cx: &mut App) {
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let held = ask::mark(&client, face.clone(), kind, on).await;
        cx.update(|cx| {
            let marks = &mut cx.default_global::<TitleStore>().marks;
            let next = marks.landed(&face.key, slot(kind), on, held);
            told_everywhere(cx);
            if let Some(next) = next {
                write(face, kind, next, cx);
            }
        });
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: &str = "movie:603";

    #[test]
    fn a_click_shows_at_once_and_a_refusal_gives_it_back() {
        let mut marks = Marks::default();
        assert_eq!(marks.click(KEY, 0), (true, true));
        assert!(marks.is_on(KEY, 0) && !marks.is_on(KEY, 1));
        assert_eq!(marks.landed(KEY, 0, true, None), None);
        assert!(!marks.is_on(KEY, 0), "refusé : comme avant");
        assert_eq!(marks.click(KEY, 0), (true, true), "et le geste se refait");
    }

    #[test]
    fn a_second_click_waits_for_the_first_and_wins() {
        let mut marks = Marks::default();
        marks.click(KEY, 0);
        assert_eq!(marks.click(KEY, 0), (false, false), "une écriture à la fois");
        assert_eq!(marks.landed(KEY, 0, true, Some(true)), Some(false));
        assert!(!marks.is_on(KEY, 0));
        assert_eq!(marks.landed(KEY, 0, false, Some(false)), None);
        assert!(!marks.is_on(KEY, 0) && marks.flying.is_empty() && marks.wanted.is_empty());
    }

    #[test]
    fn what_was_posted_elsewhere_is_known_here() {
        let mut marks = Marks {
            told: Some([HashSet::from([KEY.to_owned()]), HashSet::new()]),
            ..Marks::default()
        };
        assert!(marks.is_on(KEY, 0));
        assert_eq!(marks.click(KEY, 0), (false, true), "le clic l'en retire");
    }
}
