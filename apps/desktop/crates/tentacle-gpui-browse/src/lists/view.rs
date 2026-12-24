//! LE RENDU d'une liste : sa tête, sa barre, ses titres — en lignes, sur le mur, en grille ou regroupés.
use std::rc::Rc;

use gpui::{AnyElement, Context, Entity, IntoElement, Render, Window, canvas, div, prelude::*, px};
use tentacle_client::{CardModel, UserList, UserListPage, WatchlistRowFacts};
use tentacle_gpui_kit::cards::TitleCard;
use tentacle_gpui_kit::engine::Loadable;
use tentacle_gpui_kit::theme::film;
use tentacle_gpui_kit::{comeback, components, i18n, page};

use super::{ListPage, panel, wall};
use crate::library::flock::Laid;
use crate::library::grid::{self, Over};
use crate::library::heading::{content, content_width, list_heading};
use crate::library::skeletons;

impl ListPage {
    /// L'image dont la page porte la couleur d'elle-même : son premier titre qui en a une.
    fn own_image(&self, cx: &gpui::App) -> Option<String> {
        self.cards.iter().find_map(|card| {
            let model = card.read(cx).model();
            model.banner_url.clone().or_else(|| model.poster_url.clone())
        })
    }

    /// Le pointeur est sur un titre, ou l'a quitté.
    pub(super) fn over(&mut self, poster: Option<String>, cx: &mut Context<Self>) {
        let own = self.own_image(cx);
        self.tint.over(poster, own, cx);
    }

    /// Ce que les affiches préviennent : la page suit le pointeur.
    pub(super) fn watcher(cx: &mut Context<Self>) -> Over {
        let page = cx.entity().downgrade();
        Rc::new(move |poster, cx| {
            let _ = page.update(cx, |page, cx| page.over(poster, cx));
        })
    }

    /// Les titres montrés : la liste, moins ce qu'on vient d'en retirer.
    pub(super) fn shown(&self, cx: &gpui::App) -> Vec<Entity<TitleCard>> {
        (self.cards.iter())
            .filter(|card| !self.removed.contains(&card.read(cx).model().list_target_id))
            .cloned()
            .collect()
    }

    fn body(&mut self, found: &UserListPage, width: f32, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let shown = self.shown(cx);
        if shown.is_empty() {
            return self.empty_body(found, cx).into_any_element();
        }
        let top = f32::from(page::scroll_top(cx)) - self.body_top.get();
        if self.list_view && self.list == UserList::Watchlist {
            let rows: Vec<(CardModel, WatchlistRowFacts)> = (found.cards.iter().cloned())
                .zip(found.rows.iter().cloned())
                .filter(|(card, _)| !self.removed.contains(&card.list_target_id))
                .collect();
            return self.list_rows(rows, top, window, cx).into_any_element();
        }
        let grouped = !found.groups.is_empty();
        if self.list == UserList::Favorites && !grouped && !self.selecting && wall::fits(shown.len()) {
            for card in &shown {
                card.update(cx, |card, cx| card.set_grand(true, cx));
            }
            return self.wall(&shown, width, cx).into_any_element();
        }
        let columns = grid::columns(width, f32::from(page::width(window)));
        let card_width = grid::card_width(width, columns);
        let stride = grid::row_stride(card_width);
        for card in &shown {
            card.update(cx, |card, cx| {
                card.set_grand(false, cx);
                card.set_width(px(card_width), cx);
            });
        }
        if grouped {
            return self
                .grouped_body(&found.groups, &shown, columns, stride, cx)
                .into_any_element();
        }
        if self.selecting {
            return self.selectable_grid(&shown, columns, stride, cx).into_any_element();
        }
        let rows = grid::row_count(shown.len(), columns);
        let visible = grid::placed_rows(rows, top, f32::from(window.viewport_size().height), stride);
        let laid = Laid {
            columns,
            card: card_width,
            stride,
            top,
            view: f32::from(window.viewport_size().height),
        };
        let over = Self::watcher(cx);
        self.flock
            .grid(&shown, laid, visible, &over, window, cx)
            .into_any_element()
    }
}

impl Render for ListPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let selection_bar = self.selecting.then(|| self.selection_bar(cx));
        div()
            .relative()
            .size_full()
            .child(self.pane.element())
            .children(selection_bar)
    }
}

impl ListPage {
    /// Ce qui défile, porté d'un bloc (`carry::pane`).
    pub(super) fn content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        self.ask_matches(cx);
        self.sync_cards(cx);
        let name = match self.list {
            UserList::Watchlist => i18n::tr("common:myList"),
            UserList::Favorites => i18n::tr("common:myFavorites"),
        };
        comeback::name(name.clone(), cx);
        if !self.tint.is_worn()
            && let Some(image) = self.own_image(cx)
        {
            film::show(Some(&image), cx);
        }
        let width = content_width(window);
        let (body, line, some) = match self.found.state() {
            Loadable::Loading => {
                self.flock.waits();
                let columns = grid::columns(width, f32::from(page::width(window)));
                let waiting = skeletons(columns, grid::card_width(width, columns));
                (waiting.into_any_element(), String::new(), false)
            }
            Loadable::Failed(refused) => (
                components::error_state(i18n::tr("common:contentErrorTitle"), refused).into_any_element(),
                String::new(),
                false,
            ),
            Loadable::Ready(found) => {
                let found = self.arranged(found.clone());
                let some = found.total > 0;
                let line = if some {
                    panel::summary(self.list, &found, self.list_view)
                } else {
                    String::new()
                };
                self.feed_bar(&found, window, cx);
                let body = self.body(&found, width, window, cx);
                (self.held_body(body, cx), line, some)
            }
        };
        let head = list_heading(name, line, self.head_gestures(some, cx).into_any_element(), window);
        // Où commencent les titres : ce qui précède change de hauteur (le tiroir, « Reprendre »).
        let (body_top, scrolled) = (self.body_top.clone(), f32::from(page::scroll_top(cx)));
        let origin = f32::from(page::bounds(window).top());
        let measure = canvas(
            move |bounds, _, _| body_top.set(f32::from(bounds.top()) - origin + scrolled),
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();
        let resume = self.shows_resume(cx).then(|| {
            // La rangée a ses propres marges : elle reprend celles de la page.
            let place = div().ml(-page::PAD_LEFT).mr(-page::PAD_RIGHT);
            place.mt(px(24.0)).mb(px(8.0)).child(self.resume.clone())
        });
        content()
            .pb(px(if self.selecting { 112.0 } else { 80.0 }))
            .child(head)
            .children(some.then(|| div().mt(px(28.0)).child(self.bar.clone())))
            .children(resume)
            .child(div().relative().mt(px(24.0)).child(measure).child(body))
            .into_any_element()
    }
}
