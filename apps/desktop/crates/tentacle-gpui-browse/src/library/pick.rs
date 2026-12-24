//! « AU HASARD » : un titre pas encore vu, proposé en tête de la bibliothèque avec son décor ; un second appui
//! en propose un autre. Le tirage est celui de Jellyfin (`SortBy=Random`), sur ce que la grille montre : la
//! recherche et les filtres posés tiennent. Le titre d'après se prépare d'avance, son image comprise.
use gpui::{AnyElement, App, ClickEvent, Context, Subscription, Window, div, prelude::*, px};
use tentacle_client::{CardModel, Client, LibraryBrowseState};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, IconButton, modal, toast};
use tentacle_gpui_kit::engine::{self, Refused};
use tentacle_gpui_kit::theme::film;
use tentacle_gpui_kit::{Icon, arrival, comeback, images, page, route, t};

use super::stage::{Stage, stage};
use super::{LibraryPage, sort};
use crate::ask;
use crate::lists::play_title;

#[derive(Default)]
pub(super) struct Pick {
    /// Le titre proposé ; `None` : rien n'est proposé.
    pub card: Option<CardModel>,
    /// Celui d'après, prêt.
    next: Option<CardModel>,
    /// Les tirés, pas encore proposés, et les filtres qui les ont donnés.
    deck: Vec<String>,
    drawn_for: Option<LibraryBrowseState>,
    drawing: bool,
}

/// Le tirage : la grille montrée, ses filtres, ce qui n'est pas vu, dans le désordre. PUR.
fn drawing_state(state: &LibraryBrowseState) -> LibraryBrowseState {
    let mut wanted = sort::wire(state);
    wanted.sort_by = "Random".to_owned();
    // « En cours » est déjà un choix parmi les titres pas finis : il tient.
    if wanted.status_filter.as_deref().is_none_or(str::is_empty) {
        wanted.status_filter = Some("IsUnplayed".to_owned());
    }
    wanted
}

/// Le prochain titre du tirage : sa carte entière (résumé, logo, décor). Rend aussi ce qui reste à tirer.
async fn draw(
    client: Client,
    library: String,
    state: LibraryBrowseState,
    mut deck: Vec<String>,
    shown: Option<String>,
) -> Result<(Option<CardModel>, Vec<String>), Refused> {
    if deck.is_empty() {
        let page = ask::library_page_cards(client.clone(), library, state, 0).await?;
        deck = page.cards.into_iter().rev().map(|card| card.item.id).collect();
        // Jamais deux fois de suite le même, sauf s'il est seul.
        if deck.len() > 1 {
            deck.retain(|id| Some(id) != shown.as_ref());
        }
    }
    let Some(id) = deck.pop() else {
        return Ok((None, deck));
    };
    let card = ask::cards_by_ids(&client, vec![id]).await?.into_iter().next();
    Ok((card, deck))
}

impl LibraryPage {
    /// « Au hasard », et « Un autre ».
    pub(super) fn pick_one(&mut self, cx: &mut Context<Self>) {
        let state = drawing_state(&self.state);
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
            let answer = draw(client, library, asked, deck, shown.clone()).await;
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

    /// La scène du titre proposé.
    pub(super) fn pick_stage(&self, width: f32, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let card = self.pick.card.as_ref()?;
        let another = cx.listener(|page, _: &ClickEvent, _, cx| page.pick_one(cx));
        let close = cx.listener(|page, _: &ClickEvent, _, cx| page.close_pick(cx));
        let (play, open) = (card.clone(), card.clone());
        let label = if card.progress_percent >= 1.0 {
            t!("common:resume")
        } else {
            t!("common:play")
        };
        let actions = move |_: &mut Window, _: &mut App| {
            let row = div()
                .mt(px(20.0))
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(10.0))
                .child(
                    Button::new("library.pick.play", label)
                        .variant(ButtonVariant::Play)
                        .size(ButtonSize::Large)
                        .icon(Icon::PlayFill)
                        .on_click(move |_, _, cx| play_title(&play, cx)),
                )
                .child(
                    Button::new("library.pick.open", t!("reco:heroOpenDetail"))
                        .variant(ButtonVariant::OnMedia)
                        .size(ButtonSize::Large)
                        .on_click(move |_, _, cx| {
                            arrival::hand_over(cx, &open.item.id, open.clone());
                            route::navigate(format!("/media/{}", open.item.id).as_str(), cx);
                        }),
                )
                .child(
                    Button::new("library.pick.another", t!("mue:library.another"))
                        .variant(ButtonVariant::OnMedia)
                        .size(ButtonSize::Large)
                        .icon(Icon::Shuffle)
                        .on_click(another),
                );
            Some(row.into_any_element())
        };
        let corner = move || {
            let close = IconButton::new("library.pick.close", Icon::X)
                .variant(ButtonVariant::OnMedia)
                .title(t!("common:close"))
                .on_click(close);
            Some(close.into_any_element())
        };
        let scene = Stage {
            id: "library.pick",
            card,
            kicker: Some(t!("mue:library.pickKicker")),
            words: true,
            width,
        };
        Some(stage(&scene, actions, |_, _| None, corner, window, cx))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_draw_keeps_the_filters_and_leaves_out_what_is_seen() {
        let state = LibraryBrowseState {
            sort_by: sort::COLOR.to_owned(),
            rating_min: Some(7.0),
            is_favorite: true,
            ..LibraryBrowseState::default()
        };
        let drawn = drawing_state(&state);
        assert_eq!(
            (drawn.sort_by.as_str(), drawn.status_filter.as_deref()),
            ("Random", Some("IsUnplayed"))
        );
        assert_eq!((drawn.rating_min, drawn.is_favorite), (Some(7.0), true));
        let going = LibraryBrowseState {
            status_filter: Some("IsResumable".to_owned()),
            ..state
        };
        assert_eq!(drawing_state(&going).status_filter.as_deref(), Some("IsResumable"));
    }
}
