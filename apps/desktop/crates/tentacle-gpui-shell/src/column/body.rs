//! CE QUE PORTE LA PLAQUE — la marque, la recherche, les destinations, le pied —, en vue à elle, mise en cache.
//!
//! Quand l'image d'un film passe sous la colonne, la plaque change de couleur à chaque cran de défilement
//! (`paint::frost`) : la colonne se redessine. Son contenu, lui, n'a pas bougé : il se rejoue.
use gpui::{
    AnyElement, AnyView, App, Context, Entity, StyleRefinement, Subscription, WeakEntity, Window, div, prelude::*, px,
};

use super::{Column, SHORT, end, head, state, thin};

pub(super) struct Body {
    column: WeakEntity<Column>,
    /// La colonne change (sa liste, un menu ouvert, la page affichée) : son contenu aussi.
    _column: Subscription,
}

impl Body {
    pub(super) fn of(column: &Entity<Column>, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| Self {
            column: column.downgrade(),
            _column: cx.observe(column, |_, _, cx| cx.notify()),
        })
    }

    pub(super) fn element(body: &Entity<Self>) -> AnyElement {
        AnyView::from(body.clone())
            .cached(StyleRefinement::default().size_full())
            .into_any_element()
    }
}

impl Render for Body {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Ses images à lui (la photo du compte) : en service tant que SON dernier rendu les a demandées (I-6).
        let owner = cx.entity_id().as_u64();
        tentacle_gpui_kit::images::enter_owner(owner, cx);
        let content = self.column.update(cx, |column, cx| column.content(window, cx)).ok();
        div()
            .size_full()
            .child(tentacle_gpui_kit::images::claim(owner))
            .children(content)
    }
}

impl Column {
    fn content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> gpui::Div {
        let thin = thin();
        let tall = window.viewport_size().height;
        let short = tall < px(SHORT);
        state::set_dense(thin && short);
        let middle = self.middle(thin, f32::from(tall), cx);
        let end = end::end(self, thin, short, cx);
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .pt(px(14.0))
            .pb(px(10.0))
            .px(px(if thin { 9.0 } else { 10.0 }))
            .child(head::head(&self.me, thin, window, cx))
            .child(middle)
            .child(end)
    }
}
