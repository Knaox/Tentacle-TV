//! « Aucun résultat » (`SearchResultsView.tsx`, `nothing`) : la loupe dans son rond (56, icône 24),
//! la phrase en titre, le conseil, et « Essayer « … » » quand le moteur propose une correction.
//! Centré, 80 au-dessus et au-dessous (`py-20`).
//!
//! Quand une extension a trouvé (ou cherche encore) hors bibliothèque : la phrase dit « rien dans
//! la bibliothèque », sans loupe ni conseil, et ses sections suivent (`beyond`).
use gpui::{AnyElement, Context, div, prelude::*, px};
use tentacle_gpui_kit::components::{Button, ButtonVariant};
use tentacle_gpui_kit::theme::{self, TextScaleExt};
use tentacle_gpui_kit::{Icon, bench, i18n, icon};

use super::SearchPage;
use super::load::SearchFound;

impl SearchPage {
    pub(super) fn no_results(&self, found: &SearchFound, poster: f32, cx: &mut Context<Self>) -> AnyElement {
        let p = theme::palette();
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
            .px(px(16.0))
            .when(beyond, |message| message.pt(px(40.0)).pb(px(8.0)))
            .when(!beyond, |message| message.py(px(80.0)))
            .flex()
            .flex_col()
            .items_center()
            .text_center()
            .children(bench::probe("search-empty"))
            .children((!beyond).then(|| {
                div()
                    .mb(px(20.0))
                    .size(px(56.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .bg(p.surface_2)
                    .child(icon(Icon::MagnifyingGlass, px(24.0), p.text_tertiary))
            }))
            .child(
                div()
                    .font_family(theme::FONT_DISPLAY)
                    .text_scale(theme::HEADING_2)
                    .text_color(p.text_primary)
                    .child(i18n::tr_with(key, &[("query", found.query.clone())])),
            )
            .children((!beyond).then(|| {
                div()
                    .mt(px(8.0))
                    .max_w(px(448.0))
                    .text_size(px(14.0))
                    .line_height(px(20.0))
                    .text_color(p.text_tertiary)
                    .child(i18n::tr("search:noResultsHint"))
            }))
            .children(retry.map(|button| div().mt(px(24.0)).child(button)));
        div().child(message).child(self.external.clone()).into_any_element()
    }
}
