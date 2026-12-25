//! CHAQUE RANGÉE de « Pour vous » est une vue à elle, portée à part (`carry_whole`), comme à l'accueil : une carte qui
//! s'éclaire, une piste qui glisse ou une rangée qui approche de l'écran ne refont qu'elle. Toutes ensemble, elles
//! coûtaient plus qu'une image à 240 Hz.
use std::rc::Rc;

use gpui::{Context, Entity, IntoElement, Render, Subscription, WeakEntity, Window, div, prelude::*};
use tentacle_gpui_kit::cards::CardShape;
use tentacle_gpui_kit::rail;

use super::{RecoPage, absent, rows};

pub(super) struct RowView {
    page: WeakEntity<RecoPage>,
    key: String,
    /// Son défilement : il reste quand elle est loin de l'écran.
    track: rows::Track,
    /// Tout ce qu'elle montre vient de la page (titres, cartes arrivées, titres écartés).
    _page: Subscription,
}

impl RowView {
    pub fn new(page: &Entity<RecoPage>, key: &str, cx: &mut Context<Self>) -> Self {
        Self {
            page: page.downgrade(),
            key: key.to_owned(),
            track: Default::default(),
            _page: cx.observe(page, |_, _, cx| cx.notify()),
        }
    }
}

impl Render for RowView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let target = self.page.clone();
        let dismiss: absent::Dismiss = Rc::new(move |key, cx| {
            let _ = target.update(cx, |page, cx| page.dismiss(key, cx));
        });
        let (key, track) = (&self.key, &mut self.track);
        let row = self.page.update(cx, |page, cx| {
            let view = page.visit.current()?;
            let row = view.rows.iter().find(|row| &row.key == key)?;
            let width = rail::card_width(CardShape::Poster, window);
            let known = (&page.cards, page.dismissed.as_slice(), &dismiss);
            Some(rows::reco_row(row, width, track, known, window, cx))
        });
        div().w_full().children(row.ok().flatten())
    }
}
