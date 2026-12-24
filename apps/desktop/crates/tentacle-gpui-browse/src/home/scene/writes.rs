//! LES ÉCRITURES de la scène, une à la fois et dans l'ordre des clics : « vu », puis « plus vu », ne se croisent
//! pas en chemin. Elles vivent avec l'app, pas avec la page : quitter l'accueil n'en perd aucune.
//!
//! « Vu » efface la position de lecture dans Jellyfin, et « plus vu » ne la rend pas : le titre quitterait
//! quand même les reprises. L'annuler ici la lui rend (`ask::resume_at`).
use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use gpui::Context;
use tentacle_client::{CardStatusKind, Client, UserDataToggle};
use tentacle_gpui_kit::cards::{ask, tray::slot};
use tentacle_gpui_kit::{engine, playback};

use super::Scene;
use super::title::SceneTitle;

pub(super) struct Write {
    /// Le titre de la scène, et celui que l'écriture vise (la série, pour Ma liste).
    title: String,
    target: String,
    kind: CardStatusKind,
    on: bool,
    /// Où le remettre, en secondes : « vu » annulé.
    resume_at: Option<f64>,
}

#[derive(Default)]
pub(super) struct Writes {
    queue: VecDeque<Write>,
    busy: bool,
}

impl Write {
    /// L'écriture d'un clic sur l'état `kind` de ce titre. PUR.
    pub fn of(title: &SceneTitle, kind: CardStatusKind, on: bool) -> Self {
        let target = match kind {
            CardStatusKind::Watchlist | CardStatusKind::Favorite => title.card.list_target_id.clone(),
            CardStatusKind::Watched => title.id.clone(),
        };
        // La carte tenue est celle d'AVANT « vu » : elle sait encore où l'on en était.
        let undone = kind == CardStatusKind::Watched && !on;
        Self {
            title: title.id.clone(),
            target,
            kind,
            on,
            resume_at: ask::place_of(&title.card.item).filter(|_| undone),
        }
    }
}

async fn write(client: &Client, write: &Write, free: bool) -> bool {
    let toggle = match write.kind {
        CardStatusKind::Watchlist => UserDataToggle::Watchlist,
        CardStatusKind::Favorite => UserDataToggle::Favorite,
        CardStatusKind::Watched => UserDataToggle::Played,
    };
    if ask::set_user_data(client, toggle, &write.target, write.on)
        .await
        .is_err()
    {
        return false;
    }
    if let Some(seconds) = write.resume_at.filter(|_| free) {
        ask::resume_at(client, &write.target, seconds).await;
    }
    true
}

impl Scene {
    /// Range l'écriture ; un refus rend l'état, si aucun clic ne l'a changé depuis.
    pub(super) fn send(&self, next: Write, cx: &mut Context<Self>) {
        let writes: Rc<RefCell<Writes>> = self.writes.clone();
        writes.borrow_mut().queue.push_back(next);
        if std::mem::replace(&mut writes.borrow_mut().busy, true) {
            return;
        }
        let client = engine::client(cx);
        cx.spawn(async move |scene, cx| {
            loop {
                let next = writes.borrow_mut().queue.pop_front();
                let Some(next) = next else {
                    writes.borrow_mut().busy = false;
                    break;
                };
                // Un film en incrustation a déjà la parole : la position ne se rend pas par-dessus lui.
                let free = cx.update(|cx| !playback::film_open(cx));
                if write(&client, &next, free).await {
                    continue;
                }
                let _ = scene.update(cx, |scene, cx| {
                    if let Some(states) = scene.states.get_mut(&next.title) {
                        let state = &mut states[slot(next.kind)];
                        *state = if *state == next.on { !next.on } else { *state };
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::super::title::tests::card;
    use super::*;

    #[test]
    fn undoing_seen_gives_the_title_its_place_back() {
        let title = SceneTitle::of_resume(&card("e", "Episode", 3_000_000_000), None, None);
        let undo = Write::of(&title, CardStatusKind::Watched, false);
        assert_eq!((undo.target.as_str(), undo.resume_at), ("e", Some(300.0)));
        assert_eq!(Write::of(&title, CardStatusKind::Watched, true).resume_at, None);
        assert_eq!(Write::of(&title, CardStatusKind::Favorite, false).resume_at, None);
        // Pas entamé, presque fini : Jellyfin n'en garderait rien, ou le tiendrait pour vu.
        for at in [0, 100_000_000, 5_900_000_000] {
            let title = SceneTitle::of_resume(&card("f", "Movie", at), None, None);
            assert_eq!(Write::of(&title, CardStatusKind::Watched, false).resume_at, None);
        }
    }
}
