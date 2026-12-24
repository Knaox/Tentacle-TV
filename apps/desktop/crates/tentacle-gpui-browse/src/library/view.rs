//! LE RENDU d'une bibliothèque : la tête, la scène (la série en cours, le titre tiré au hasard), la barre, le
//! spectre, la grille — celles de ses rangées que l'écran montre.
use std::rc::Rc;

use gpui::{AnyElement, ClickEvent, Context, Div, IntoElement, Render, Window, canvas, div, prelude::*, px};
use tentacle_gpui_kit::components::{self, Button};
use tentacle_gpui_kit::engine::{Loadable, Resource};
use tentacle_gpui_kit::theme::{self, film};
use tentacle_gpui_kit::{Icon, carry, comeback, i18n, page, t};

use super::flock::Laid;
use super::heading::{content, content_width, library_heading};
use super::{LibraryPage, deletion_host, grid, prepare, series, stage};

impl LibraryPage {
    /// La bibliothèque est de séries : on demande où l'on en est, une fois.
    fn ask_series(&mut self, cx: &mut Context<Self>) {
        let kind = self.library().and_then(|entry| entry.view.collection_type.as_deref());
        if self.series.is_some() || kind != Some("tvshows") {
            return;
        }
        let id = self.id.clone();
        self.series = Some(Resource::cached(
            cx,
            prepare::key("library.series", &self.id),
            series::FRESH,
            |page: &mut Self| page.series.get_or_insert_with(Resource::idle),
            move |client| series::series_now(client, id),
        ));
    }

    /// Ce que la barre montre : l'invite de sa recherche, les genres, le nombre ; « Sélectionner » une fois
    /// le droit connu (sans lui, rien).
    fn feed_bar(&mut self, name: &str, window: &mut Window, cx: &mut Context<Self>) {
        let invite = i18n::tr_with("common:searchInLibrary", &[("name", name.to_owned())]);
        let genres = self.genres.get().cloned().unwrap_or_default();
        let total = matches!(self.first, Loadable::Ready(())).then_some(self.total);
        self.bar.update(cx, |bar, cx| {
            bar.set_invite(invite, window, cx);
            bar.set_genres(genres, cx);
            bar.set_total(total, cx);
        });
        if self.deletion.allowed() && !self.deletion.slot_set {
            self.deletion.slot_set = true;
            let slot = deletion_host::select_slot(cx.entity().downgrade());
            self.bar.update(cx, |bar, cx| bar.set_actions(Some(slot), cx));
        }
    }

    fn body(&mut self, name: &str, width: f32, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let columns = grid::columns(width, f32::from(page::width(window)));
        let card_width = grid::card_width(width, columns);
        let stride = grid::row_stride(card_width);
        let rows = grid::row_count(self.shelf.shown.len(), columns);
        let top = f32::from(page::scroll_top(cx)) - self.grid_top.get();
        let visible = {
            let view = f32::from(window.viewport_size().height);
            if self.deletion.active {
                grid::visible_rows(rows, top, view, stride)
            } else {
                grid::placed_rows(rows, top, view, stride)
            }
        };
        // La fin approche (deux rangées) : la page suivante part.
        if self.next.is_some() && visible.end + 2 >= rows && matches!(self.first, Loadable::Ready(())) {
            self.load_more(cx);
        }
        // Seules les affiches montées prennent leur largeur.
        let mounted = visible.start * columns..(visible.end * columns).min(self.shelf.shown.len());
        for card in &self.shelf.shown[mounted] {
            card.update(cx, |card, cx| card.set_width(px(card_width), cx));
        }
        match &self.first {
            Loadable::Loading => {
                self.flock.waits();
                skeletons(columns, card_width).into_any_element()
            }
            Loadable::Failed(refused) => {
                components::error_state(i18n::tr("common:contentErrorTitle"), refused).into_any_element()
            }
            Loadable::Ready(()) if self.shelf.shown.is_empty() => self.empty(name, cx),
            Loadable::Ready(()) if self.deletion.active => {
                crate::deletion::selectable_grid(self, &self.shelf.shown, columns, (card_width, stride), visible, cx)
                    .into_any_element()
            }
            Loadable::Ready(()) => {
                let page = cx.entity().downgrade();
                let over: grid::Over = Rc::new(move |poster, cx| {
                    let _ = page.update(cx, |page, cx| page.over(poster, cx));
                });
                let laid = Laid {
                    columns,
                    card: card_width,
                    stride,
                    top,
                    view: f32::from(window.viewport_size().height),
                };
                self.flock
                    .grid(&self.shelf.shown, laid, visible, &over, window, cx)
                    .into_any_element()
            }
        }
    }

    /// Sous la grille ENTIÈRE d'une recherche : ce que la bibliothèque n'a pas, du même type qu'elle.
    fn beyond(&self, card_width: f32, cx: &mut Context<Self>) -> Option<Div> {
        let whole = matches!(self.first, Loadable::Ready(())) && self.next.is_none() && !self.deletion.active;
        if !whole {
            return None;
        }
        let kind = match self.library().and_then(|entry| entry.view.collection_type.as_deref()) {
            Some("movies") => Some(tentacle_client::ExternalKind::Movie),
            Some("tvshows") => Some(tentacle_client::ExternalKind::Series),
            _ => None,
        };
        self.external
            .update(cx, |external, _| external.show(kind, Some(12), card_width));
        Some(div().pb(px(40.0)).child(self.external.clone()))
    }
}

/// Une page qui n'a encore rien : deux rangées d'affiches en attente.
pub(crate) fn skeletons(columns: usize, card_width: f32) -> Div {
    let line = |row: usize| {
        div().flex().gap(px(grid::GAP)).children((0..columns).map(move |index| {
            components::skeleton(
                ("poster-skeleton", row * 100 + index),
                px(card_width),
                px(card_width * 1.5),
                theme::RADIUS_LG,
            )
        }))
    };
    div().flex().flex_col().gap(px(72.0)).child(line(0)).child(line(1))
}

impl Render for LibraryPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let selection_bar = self.deletion.active.then(|| crate::deletion::selection_bar(self, cx));
        div()
            .relative()
            .size_full()
            .child(self.pane.element())
            .children(selection_bar)
    }
}

impl LibraryPage {
    /// Ce qui défile, porté d'un bloc (`carry::pane`).
    pub(super) fn content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        // Une bibliothèque absente de la liste n'a pas de page (`Library.tsx`) : la musique, les
        // listes de lecture et les collections n'y sont jamais (D-15), une supprimée non plus.
        if self.libraries.get().is_some() && self.library().is_none() {
            return crate::not_found::not_found_body(window, cx);
        }
        self.ask_series(cx);
        let name = self.library().map(|entry| entry.view.name.clone()).unwrap_or_default();
        if !name.is_empty() {
            comeback::name(name.clone(), cx);
        }
        self.feed_bar(&name, window, cx);
        let width = content_width(window);
        // La scène de la page habille la page ; une affiche visée l'emporte le temps du survol.
        if !self.tint.is_worn()
            && let Some(image) = self.own_image()
        {
            film::show(Some(&image), cx);
        }
        let selecting = self.deletion.active;
        let hazard = (!selecting && self.total > 1).then(|| {
            Button::new("library.pick", t!("mue:library.random"))
                .icon(Icon::Shuffle)
                .on_click(cx.listener(|page, _: &ClickEvent, _, cx| page.pick_one(cx)))
                .into_any_element()
        });
        let head = library_heading(name.clone(), self.facts(), hazard, window);
        let pick = self.pick_stage(width, window, cx);
        let scene = pick.shown.or_else(|| self.series_stage(width, window, cx));
        // Une scène qui s'en va n'a plus de place : elle se fond sous ce qui remonte, ou sous la suivante.
        let leaving = pick.leaving.map(|old| {
            let place = div().absolute().top(px(stage::FOOT)).left_0().child(old);
            div().relative().h(px(0.0)).child(place)
        });
        let body = self.body(&name, width, window, cx);
        let card_width = grid::card_width(width, grid::columns(width, f32::from(page::width(window))));
        let beyond = self.beyond(card_width, cx);
        // Où commence la grille : ce qui la précède change de hauteur (la scène, le tiroir, le spectre).
        let (grid_top, scrolled) = (self.grid_top.clone(), f32::from(page::scroll_top(cx)));
        let origin = f32::from(page::bounds(window).top());
        let measure = canvas(
            move |bounds, _, _| grid_top.set(f32::from(bounds.top()) - origin + scrolled),
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();
        let posters = div()
            .id("library.posters")
            .relative()
            .on_hover(cx.listener(|page, hovered: &bool, _, cx| page.hold(*hovered, cx)))
            .child(measure)
            .child(body);
        content()
            // Sous les cases, les rangées se montent d'après le défilement.
            .children(selecting.then(carry::pin))
            .pb(px(if selecting { 112.0 } else { 80.0 }))
            .child(self.flow.head())
            .child(head)
            .children(leaving)
            .children(scene.map(|scene| div().mt(px(stage::FOOT)).child(scene)))
            .child(self.flow.block("bar", div().pt(px(28.0)).child(self.bar.clone())))
            .child(self.flow.block("spectrum", self.spectrum.clone()))
            .child(self.flow.block("posters", posters))
            .children(beyond.map(|beyond| self.flow.block("beyond", beyond)))
            .into_any_element()
    }
}
