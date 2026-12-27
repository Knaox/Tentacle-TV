//! « AU HASARD » : un titre pas encore vu, proposé en tête de la bibliothèque avec son décor ; un second appui
//! en propose un autre. Le tirage est au moteur (`library::wall::pick`) : la recherche et les filtres
//! posés tiennent. Le titre d'après se prépare d'avance, son image comprise.
use gpui::{App, Context, EntityId, Subscription, px};
use tentacle_client::{CardModel, LibraryBrowseState};
use tentacle_gpui_kit::components::{modal, toast};
use tentacle_gpui_kit::engine;
use tentacle_gpui_kit::motion::swap::Swap;
use tentacle_gpui_kit::theme::film;
use tentacle_gpui_kit::{comeback, images, page, route, t};

use super::LibraryPage;
use crate::ask;

pub(super) struct Pick {
    /// Le titre proposé ; `None` : rien n'est proposé.
    pub card: Option<CardModel>,
    /// L'un chasse l'autre.
    pub swap: Swap<CardModel>,
    /// Celui d'après, prêt.
    next: Option<CardModel>,
    /// Les tirés, pas encore proposés, et les filtres qui les ont donnés.
    deck: Vec<String>,
    drawn_for: Option<LibraryBrowseState>,
    drawing: bool,
}

impl Pick {
    pub(super) fn new(owner: EntityId) -> Self {
        Self {
            card: None,
            swap: Swap::new(owner, "library.pick"),
            next: None,
            deck: Vec::new(),
            drawn_for: None,
            drawing: false,
        }
    }
}

impl LibraryPage {
    /// « Au hasard », et « Un autre ».
    pub(super) fn pick_one(&mut self, cx: &mut Context<Self>) {
        let state = self.state.clone();
        if self.pick.drawn_for.as_ref() != Some(&state) {
            (self.pick.deck, self.pick.next) = (Vec::new(), None);
            self.pick.drawn_for = Some(state);
        }
        match self.pick.next.take() {
            Some(card) => {
                self.propose(card, cx);
                self.draw_next(false, cx);
            }
            None => self.draw_next(true, cx),
        }
    }

    fn propose(&mut self, card: CardModel, cx: &mut Context<Self>) {
        film::show_any(&[card.banner_url.as_deref(), card.poster_url.as_deref()], cx);
        if self.pick.card.is_none() {
            // La scène s'ouvre en tête de page : on y remonte.
            page::set_scroll_top(px(0.0), cx);
        }
        self.pick.card = Some(card);
        cx.notify();
    }

    /// Tire un titre ; `now` : pour le montrer, sinon pour l'avoir prêt.
    fn draw_next(&mut self, now: bool, cx: &mut Context<Self>) {
        if self.pick.drawing {
            return;
        }
        let Some(state) = self.pick.drawn_for.clone() else {
            return;
        };
        self.pick.drawing = true;
        let (client, library, deck) = (engine::client(cx), self.id.clone(), std::mem::take(&mut self.pick.deck));
        let shown = self.pick.card.as_ref().map(|card| card.item.id.clone());
        let asked = state.clone();
        cx.spawn(async move |page, cx| {
            let answer = ask::pick_one(&client, library, asked, deck, shown.clone()).await;
            let _ = page.update(cx, |page, cx| {
                page.pick.drawing = false;
                if page.pick.drawn_for.as_ref() != Some(&state) {
                    return;
                }
                let Ok((card, deck)) = answer else {
                    if now {
                        toast::show(cx, t!("common:contentErrorTitle"));
                    }
                    return;
                };
                page.pick.deck = deck;
                match card {
                    Some(card) if now => {
                        page.propose(card, cx);
                        page.draw_next(false, cx);
                    }
                    Some(card) => {
                        for url in [&card.banner_url, &card.logo_url].into_iter().flatten() {
                            images::fetch_ahead(url.clone(), cx);
                        }
                        page.pick.next = Some(card).filter(|card| Some(&card.item.id) != shown.as_ref());
                    }
                    None if now => toast::show(cx, t!("mue:library.nothingUnseen")),
                    None => {}
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// Échap referme le titre proposé avant de quitter la page ; une fenêtre ou un menu ouvert passe avant lui.
    pub(super) fn escape_closes_pick(cx: &mut Context<Self>) -> Subscription {
        let page = cx.entity().downgrade();
        App::intercept_keystrokes(cx, move |event, window, cx| {
            // Une saisie en cours (la recherche ⌘K, celle de la barre) garde sa touche.
            let typing = window.context_stack().iter().any(|context| context.contains("Input"));
            if event.keystroke.key != "escape" || typing || modal::covers(cx) || comeback::escape_is_spent() {
                return;
            }
            let shut = page.update(cx, |page, cx| {
                let here = route::current(cx).path == format!("/library/{}", page.id);
                let shown = here && page.pick.card.is_some();
                if shown {
                    page.close_pick(cx);
                }
                shown
            });
            if shut.unwrap_or(false) {
                comeback::escape_spent();
            }
        })
    }

    pub(super) fn close_pick(&mut self, cx: &mut Context<Self>) {
        self.pick.card = None;
        self.wear_own(cx);
        cx.notify();
    }
}
