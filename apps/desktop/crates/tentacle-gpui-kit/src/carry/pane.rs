//! LE CADRE D'UNE PAGE QUI DÉFILE, son contenu porté d'un bloc. Une page se redessinait en entier à chaque cran : le
//! défilement réveille la vue où il est écrit, et c'était la sienne. Ici il vit dans une vue à part ; le contenu ne se
//! reconstruit que quand la page change.
//!
//! ```ignore
//! // Au constructeur, une fois :          pane: Pane::new("stats-page", &scroll, Self::content, cx)
//! // Au rendu, pour toute la page :       self.pane.element()
//! fn content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement
//! ```
//! ⚠️ Le contenu ne lit pas le défilement : il ne se redessine plus avec lui. Ce qui en dépend (une liste fenêtrée)
//! borne sa course par `Window::limit_carry`.
use gpui::{
    AnyElement, AnyView, App, Context, Entity, ScrollHandle, SharedString, Subscription, WeakEntity, Window, div,
    prelude::*,
};

use super::carry_whole;

pub type Draw<P> = fn(&mut P, &mut Window, &mut Context<P>) -> AnyElement;

pub struct Pane {
    frame: AnyView,
}

struct Frame {
    id: SharedString,
    /// Un geste de côté (une rangée qu'on fait défiler) ne fait pas défiler la page.
    vertical: bool,
    scroll: ScrollHandle,
    content: AnyView,
}

struct Content<P: 'static> {
    page: WeakEntity<P>,
    draw: Draw<P>,
    /// Elle remplit sa boîte (un rail, un panneau) ; sinon, sa hauteur est celle de son contenu.
    fills: bool,
    _page: Subscription,
}

/// Un morceau d'une vue `P`, en vue à lui : il ne se reconstruit que quand `P` change, pas quand une de ses voisines
/// s'anime (le décor d'une scène sous ses mots). À poser par `carry` ou `carry_whole`.
pub fn part<P: 'static>(page: &Entity<P>, draw: Draw<P>, cx: &mut App) -> AnyView {
    content(page, false, draw, cx)
}

/// Comme `part`, pour un morceau qui remplit la boîte où `carry_in` le pose (un rail, un panneau).
pub fn filling_part<P: 'static>(page: &Entity<P>, draw: Draw<P>, cx: &mut App) -> AnyView {
    content(page, true, draw, cx)
}

fn content<P: 'static>(page: &Entity<P>, fills: bool, draw: Draw<P>, cx: &mut App) -> AnyView {
    let part = cx.new(|cx| Content {
        page: page.downgrade(),
        draw,
        fills,
        _page: cx.observe(page, |_, _, cx| cx.notify()),
    });
    part.into()
}

impl Pane {
    pub fn new<P: 'static>(
        id: impl Into<SharedString>,
        scroll: &ScrollHandle,
        draw: Draw<P>,
        cx: &mut Context<P>,
    ) -> Self {
        Self::framed(id.into(), false, scroll, draw, cx)
    }

    /// Une page qui porte des rangées : un geste de côté est à elles.
    pub fn vertical<P: 'static>(
        id: impl Into<SharedString>,
        scroll: &ScrollHandle,
        draw: Draw<P>,
        cx: &mut Context<P>,
    ) -> Self {
        Self::framed(id.into(), true, scroll, draw, cx)
    }

    fn framed<P: 'static>(
        id: SharedString,
        vertical: bool,
        scroll: &ScrollHandle,
        draw: Draw<P>,
        cx: &mut Context<P>,
    ) -> Self {
        let content = part(&cx.entity(), draw, cx);
        let frame = cx.new(|_| Frame {
            id,
            vertical,
            scroll: scroll.clone(),
            content,
        });
        Self { frame: frame.into() }
    }

    /// Le cadre, à la taille de son parent.
    pub fn element(&self) -> AnyElement {
        self.frame.clone().into_any_element()
    }
}

impl Render for Frame {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .id(self.id.clone())
            .size_full()
            .overflow_y_scroll()
            .when(self.vertical, |frame| frame.restrict_scroll_to_axis())
            .track_scroll(&self.scroll)
            .children(crate::bench::probe(self.id.clone()))
            .child(carry_whole(self.content.clone()))
    }
}

impl<P: 'static> Render for Content<P> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let draw = self.draw;
        let content = self.page.update(cx, |page, cx| draw(page, window, cx));
        div()
            .w_full()
            .when(self.fills, |part| part.h_full())
            .children(content.ok())
    }
}

#[cfg(test)]
#[path = "pane_tests.rs"]
mod tests;
