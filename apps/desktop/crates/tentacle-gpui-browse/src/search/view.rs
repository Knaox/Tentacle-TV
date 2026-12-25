//! CE QUE LA PAGE DE RECHERCHE MONTRE sous son champ : l'accueil de la recherche, la première attente, les
//! résultats ou leur absence ; ses puces par type ; ses couleurs, celles du premier résultat.
use gpui::{AnyElement, Context, div, prelude::*, px};
use tentacle_gpui_kit::cards::density;
use tentacle_gpui_kit::engine::Loadable;
use tentacle_gpui_kit::{components, i18n, page, theme};

use super::header::SearchTab;
use super::{EPISODE_COLUMNS, POSTER_MIN, SearchPage, header, top};
use crate::library::grid;

impl SearchPage {
    /// Ce que la page montre sous son champ.
    pub(super) fn body(&mut self, width: f32, cx: &mut Context<Self>) -> AnyElement {
        let normal = (((width + grid::GAP) / (POSTER_MIN + grid::GAP)).floor() as usize).max(1);
        let size = density::current();
        let poster = grid::card_width(width, size.columns(normal));
        let episode = grid::card_width(width, size.columns(EPISODE_COLUMNS));
        if self.query.is_empty() {
            return self.empty_page(cx);
        }
        let found = match self.found.state() {
            Loadable::Ready(found) => found.clone(),
            Loadable::Failed(refused) => {
                return components::error_state(i18n::tr("common:contentErrorTitle"), refused).into_any_element();
            }
            // La réponse d'avant tient l'écran jusqu'à la suivante.
            Loadable::Loading => match &self.shown {
                Some(before) => before.clone(),
                None => return top::skeleton(width),
            },
        };
        if found.is_empty() {
            self.no_results(&found, poster, cx)
        } else {
            self.results(&found, (width, poster, episode), cx)
        }
    }

    /// Les puces par type, et ce que la recherche a trouvé en tout.
    pub(super) fn heading(&self, cx: &mut Context<Self>) -> gpui::Div {
        let found = self.shown.as_ref();
        let totals = found.map(|found| found.totals).unwrap_or_default();
        let episodes = found.map(|found| found.episodes.len() as i64);
        let page = cx.entity().downgrade();
        let tabs = header::tabs(
            self.tab,
            |tab| match tab {
                SearchTab::All => None,
                SearchTab::Movies => totals[0],
                SearchTab::Series => totals[1],
                SearchTab::Collections => totals[2],
                SearchTab::People => totals[3],
                SearchTab::Episodes => episodes,
            },
            move |tab, cx| {
                let _ = page.update(cx, |page, cx| page.set_tab(tab, cx));
            },
        );
        div()
            .mt(px(22.0))
            .mb(px(20.0))
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(px(14.0))
            .child(header::status(found.filter(|found| !found.is_empty())))
            .child(tabs)
    }

    /// Les couleurs du premier résultat ; sans lui, celles du thème.
    pub(super) fn dress(&self, cx: &mut Context<Self>) {
        let pictures = self
            .shown
            .as_ref()
            .filter(|_| !self.query.is_empty())
            .map(top::pictures);
        match pictures.filter(|urls| urls.iter().any(Option::is_some)) {
            Some(urls) => theme::film::show_any(&urls, cx),
            None if self.found.is_loading() && !self.query.is_empty() => {}
            None if page::speaks() => theme::film::clear(cx),
            None => {}
        }
    }
}
