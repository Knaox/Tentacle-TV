//! « Aucun résultat » : la phrase en titre, le conseil, et « Essayer « … » » quand le moteur propose une
//! correction — à la place du premier résultat, sans dessin.
//!
//! Quand une extension a trouvé (ou cherche encore) hors bibliothèque : la phrase dit « rien dans la
//! bibliothèque », sans conseil, et ses sections suivent (`beyond`).
use gpui::{AnyElement, Context, div, prelude::*, px};
use tentacle_gpui_kit::components::{Button, ButtonVariant};
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{Icon, bench, i18n};

use super::SearchPage;
use super::header::heading;
use super::load::SearchFound;

impl SearchPage {
    pub(super) fn no_results(&self, found: &SearchFound, poster: f32, cx: &mut Context<Self>) -> AnyElement {
        let retry = found.correction.clone().map(|term| {
            let label = i18n::tr_with("common:tryCorrection", &[("term", term.clone())]);
            Button::new("search.empty.retry", label)
                .icon(Icon::MagnifyingGlass)
                .variant(ButtonVariant::Solid)
                .on_click(cx.listener(move |page, _, window, cx| page.search_for(term.clone(), window, cx)))
        });
        // Hors bibliothèque : toutes les sections, à la largeur des affiches de la page.
        let beyond = self.external.update(cx, |external, _| {
            external.show(None, None, poster);
            external.beyond()
        });
        let key = if beyond {
            "search:noLibraryResults"
        } else {
            "search:noResults"
        };
        let message = div()
            .relative()
            .children(bench::probe("search-empty"))
            .child(heading(i18n::tr_with(key, &[("query", found.query.clone())])))
            .children((!beyond).then(|| {
                div()
                    .mt(px(8.0))
                    .max_w(px(620.0))
                    .text_size(px(16.5))
                    .line_height(px(25.0))
                    .text_color(theme::palette().text_secondary)
                    .child(i18n::tr("search:noResultsHint"))
            }))
            .children(retry.map(|button| div().mt(px(22.0)).flex().child(button)));
        div().child(message).child(self.external.clone()).into_any_element()
    }
}
