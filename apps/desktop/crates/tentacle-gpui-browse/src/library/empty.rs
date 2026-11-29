//! Une grille qui ne rend rien — et la sortie qui va avec (`LibraryGridEmpty.tsx`, `EmptyFrame`) :
//! une RECHERCHE à zéro dit ce qui a été cherché et propose de chercher dans tout Tentacle (la
//! palette, la saisie posée), puis « Effacer la recherche et les filtres » ; FILTRÉE à zéro rend
//! la clé (« Réinitialiser ») ; réellement VIDE mène aux bibliothèques.
//!
//! Écart : la correction du moteur (« Essayer … », `SearchSuggestions`) n'est pas proposée.
use gpui::{AnyElement, Context, Div, div, prelude::*, px};
use tentacle_client::LibraryBrowseState;
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant};
use tentacle_gpui_kit::theme::{self, TextScaleExt};
use tentacle_gpui_kit::{Icon, bench, i18n, icon, route};

use super::LibraryPage;

/// Une recherche ou des filtres posés (le tri n'en est pas un).
fn filtered(state: &LibraryBrowseState) -> bool {
    let bare = LibraryBrowseState {
        sort_by: state.sort_by.clone(),
        sort_order: state.sort_order.clone(),
        ..LibraryBrowseState::default()
    };
    *state != bare
}

/// `EmptyFrame` : la pastille d'icône à l'encre de carte (64, icône 28), puis le reste, centré.
fn frame(which: Icon) -> Div {
    let p = theme::palette();
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(20.0))
        .py(px(80.0))
        .text_center()
        .children(bench::probe("library.empty"))
        .child(
            div()
                .size(px(64.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(p.surface_2)
                .shadow(theme::box_shadow(theme::shadows().shadow_edge))
                .child(icon(which, px(28.0), p.text_tertiary)),
        )
}

impl LibraryPage {
    /// L'état vide de la grille ; `name` : la bibliothèque (« Films »).
    pub(super) fn empty(&self, name: &str, cx: &mut Context<Self>) -> AnyElement {
        let p = theme::palette();
        let query = self.state.search.trim().to_owned();
        if !query.is_empty() {
            let everywhere = query.clone();
            return frame(Icon::MagnifyingGlassMinus)
                .child(
                    div()
                        .max_w(px(448.0))
                        .text_size(px(16.0))
                        .line_height(px(24.0))
                        .text_color(p.text_secondary)
                        .child(i18n::tr_with(
                            "common:noResultsFor",
                            &[("query", query), ("name", name.to_owned())],
                        )),
                )
                .child(
                    Button::new("library.empty.everywhere", i18n::tr("common:searchEverywhere"))
                        .icon(Icon::MagnifyingGlass)
                        .variant(ButtonVariant::Solid)
                        .on_click(move |_, window, cx| crate::search::palette::open_with(&everywhere, window, cx)),
                )
                .child(
                    Button::new("library.empty.reset", i18n::tr("common:resetSearchAndFilters"))
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Small)
                        .on_click(cx.listener(|page, _, window, cx| page.reset_all(window, cx))),
                )
                .into_any_element();
        }
        let filtered = filtered(&self.state);
        let (which, title, hint) = if filtered {
            (Icon::FunnelX, "library:emptyFilteredTitle", "library:emptyFilteredHint")
        } else {
            (Icon::FilmSlate, "library:emptyTitle", "library:emptyHint")
        };
        let action = if filtered {
            Button::new("library.empty.reset", i18n::tr("common:resetFilters"))
                .variant(ButtonVariant::Solid)
                .on_click(cx.listener(|page, _, window, cx| page.reset_all(window, cx)))
        } else {
            Button::new("library.empty.browse", i18n::tr("common:browseLibraries"))
                .variant(ButtonVariant::Solid)
                .on_click(|_, _, cx| route::navigate("/", cx))
        };
        frame(which)
            .child(
                div()
                    .max_w(px(448.0))
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .text_scale(theme::HEADING_2)
                            .text_color(p.text_primary)
                            .child(i18n::tr(title)),
                    )
                    .child(
                        div()
                            .text_size(px(14.0))
                            .line_height(px(20.0))
                            .text_color(p.text_tertiary)
                            .child(i18n::tr(hint)),
                    ),
            )
            .child(action)
            .into_any_element()
    }

    /// Recherche ET filtres retirés : la barre vide son champ, la grille repart à son signal.
    fn reset_all(&mut self, window: &mut gpui::Window, cx: &mut Context<Self>) {
        self.bar.update(cx, |bar, cx| bar.reset_all(window, cx));
    }
}
