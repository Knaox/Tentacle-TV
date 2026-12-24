//! « AFFINER » (`/recommendations/refine`) : la pile à juger au milieu — une affiche, deux derrière —, à
//! gauche ce qu'elle raconte, à droite les touches ; dessous, les cinq gestes (annuler, pas pour moi, coup de
//! cœur, j'aime, passer). La page prend les couleurs de l'affiche du dessus. Clavier : ← pas pour moi, → j'aime,
//! ↑ coup de cœur, ↓ passer, Z / ⌫ / ⌘Z annuler, Espace ou I déplie le synopsis. Toute la séance est au moteur
//! (`session.rs`) ; la page ne fait que la montrer.
//!
//! Le glissé à la souris, ses tampons et l'envol de la carte jugée : `drag.rs`. Un clic sur l'affiche ouvre sa
//! fiche, ou la page de l'extension pour un titre hors bibliothèque (`open.rs`).
mod card;
mod chrome;
mod drag;
mod open;
mod session;
mod side;
mod view;

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{
    Bounds, Context, FocusHandle, IntoElement, KeyDownEvent, Pixels, Render, ScrollHandle, Window, div, prelude::*,
};
use serde_json::Value;
use tentacle_client::{SwipeAction, SwipeDeck, SwipeVerdict};
use tentacle_gpui_kit::{engine, page};

use crate::frame::page_frame;
use session::{details, key_of, next_batch, reduce, write};

/// La file se complète quand il ne reste que six cartes.
const REFILL_AT: usize = 6;

pub struct RefinePage {
    deck: SwipeDeck,
    exclude: Vec<String>,
    tmdb: bool,
    failed: bool,
    fetching: bool,
    /// Le jugement n'a pas été écrit : la carte est revenue (`saveFailed`).
    save_failed: bool,
    /// Le synopsis est déplié en entier.
    info_open: bool,
    /// Les versos demandés (`None` : en vol).
    versos: HashMap<String, Option<Value>>,
    focus: FocusHandle,
    scroll: ScrollHandle,
    /// Le glissé de la carte du dessus et l'envol de la carte jugée (`drag.rs`).
    gesture: drag::Gesture,
    /// Les couleurs des affiches qui suivent, lues d'avance : la page ne les attend pas.
    skins: Option<gpui::Task<()>>,
    /// La place de la carte du dessus dans la fenêtre : un clic ouvre sa page depuis elle (`open.rs`).
    top_place: Rc<Cell<Option<Bounds<Pixels>>>>,
}

impl RefinePage {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        // Le clavier juge sans clic préalable (`useSwipeKeyboard` écoute la fenêtre).
        window.focus(&focus, cx);
        let mut page = Self {
            deck: SwipeDeck::default(),
            exclude: Vec::new(),
            tmdb: true,
            failed: false,
            fetching: false,
            save_failed: false,
            info_open: false,
            versos: HashMap::new(),
            focus,
            scroll: page::scroll(cx),
            gesture: Default::default(),
            skins: None,
            top_place: Rc::default(),
        };
        page.refill(cx);
        page
    }

    /// Un lot de plus, quand la file s'épuise (ou au premier passage).
    fn refill(&mut self, cx: &mut Context<Self>) {
        let state = &self.deck;
        let wanted = !state.loaded || (!state.exhausted && state.queue.len() <= REFILL_AT);
        if self.fetching || self.failed || !wanted {
            return;
        }
        self.fetching = true;
        // La première pile : la page quittée tient jusqu'à elle (`INSTANTANE.md`).
        let first = (!self.deck.loaded).then(tentacle_gpui_kit::activity::first_load);
        let (client, exclude) = (engine::client(cx), self.exclude.clone());
        cx.spawn(async move |page, cx| {
            let _first = first;
            let batch = next_batch(&client, exclude).await;
            let Some((cards, counts, tmdb)) = batch else {
                let _ = page.update(cx, |page, cx| {
                    page.fetching = false;
                    page.failed = true;
                    cx.notify();
                });
                return;
            };
            let Ok(state) = page.read_with(cx, |page, _| page.deck.clone()) else {
                return;
            };
            let reduced = reduce(&client, state, SwipeAction::Loaded { cards, counts }).await;
            let _ = page.update(cx, |page, cx| {
                page.fetching = false;
                page.tmdb = tmdb;
                if let Some((deck, exclude)) = reduced {
                    page.deck = deck;
                    page.exclude = exclude;
                }
                page.fetch_versos(cx);
                cx.notify();
            });
        })
        .detach();
    }

    /// Le verso des deux cartes du dessus (elles montent habillées), et leur page hors bibliothèque.
    fn fetch_versos(&mut self, cx: &mut Context<Self>) {
        self.want_pages(cx);
        let cards: Vec<Value> = self.deck.queue.iter().take(2).cloned().collect();
        for card in cards {
            let key = key_of(&card);
            if self.versos.contains_key(&key) {
                continue;
            }
            self.versos.insert(key.clone(), None);
            let client = engine::client(cx);
            cx.spawn(async move |page, cx| {
                let found = details(&client, &card).await;
                let _ = page.update(cx, |page, cx| {
                    page.versos.insert(key, found);
                    cx.notify();
                });
            })
            .detach();
        }
    }

    /// La pile montrée : sans la carte qui vient de partir.
    fn visible(&self) -> impl Iterator<Item = &Value> {
        let gone = self.gesture.gone.as_deref();
        self.deck
            .queue
            .iter()
            .filter(move |card| gone != Some(key_of(card).as_str()))
    }

    /// La clé de la carte du dessus, telle qu'on la voit.
    fn top_key(&self) -> Option<String> {
        self.visible().next().map(key_of)
    }

    /// Un verdict (ou l'annulation du dernier, `None`) : le moteur rend l'état suivant, le
    /// serveur le garde ; refusé, la carte revient.
    fn judge(&mut self, verdict: Option<SwipeVerdict>, cx: &mut Context<Self>) {
        let card = match verdict {
            Some(_) => self.deck.queue.first().cloned(),
            None => self.deck.history.last().map(|judged| judged.card.clone()),
        };
        let Some(card) = card else { return };
        self.info_open = false;
        let (client, state) = (engine::client(cx), self.deck.clone());
        cx.spawn(async move |page, cx| {
            let action = match verdict {
                Some(verdict) => SwipeAction::Judged { verdict },
                None => SwipeAction::Undone,
            };
            if let Some((deck, exclude)) = reduce(&client, state.clone(), action).await {
                let _ = page.update(cx, |page, cx| {
                    page.deck = deck;
                    page.exclude = exclude;
                    page.settled(cx);
                    page.save_failed = false;
                    page.fetch_versos(cx);
                    page.refill(cx);
                    cx.notify();
                });
            }
            if !write(&client, &card, verdict).await && verdict.is_some() {
                let _ = page.update(cx, |page, cx| {
                    page.gesture.gone = None;
                    page.deck = state;
                    page.save_failed = true;
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn on_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let keystroke = &event.keystroke;
        if event.is_held || keystroke.modifiers.alt {
            return;
        }
        let modifiers = keystroke.modifiers;
        let key = keystroke.key.as_str();
        if modifiers.platform || modifiers.control {
            if key == "z" && !modifiers.shift {
                self.decide(None, window, cx);
            }
            return;
        }
        let top = !self.deck.queue.is_empty();
        match key {
            "left" if top => self.decide(Some(SwipeVerdict::Dislike), window, cx),
            "right" if top => self.decide(Some(SwipeVerdict::Like), window, cx),
            "up" if top => self.decide(Some(SwipeVerdict::Superlike), window, cx),
            "down" if top => self.decide(Some(SwipeVerdict::Skip), window, cx),
            "backspace" | "z" => self.decide(None, window, cx),
            "space" | "i" if top => {
                self.info_open = !self.info_open;
                cx.notify();
            }
            _ => return,
        }
        cx.stop_propagation();
    }
}

impl Render for RefinePage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = self.body(window, cx);
        let content = div()
            .id("refine")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key))
            .child(body);
        page_frame("refine-scroll", &self.scroll, content.into_any_element())
    }
}
