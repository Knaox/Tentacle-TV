//! Une grille qui ne rend rien — et la sortie qui va avec (`LibraryGridEmpty.tsx`, `EmptyFrame`) :
//! une RECHERCHE à zéro dit ce qui a été cherché et propose de chercher dans tout Tentacle (la
//! palette, la saisie posée), puis « Effacer la recherche et les filtres » ; FILTRÉE à zéro rend
//! la clé (« Réinitialiser ») ; réellement VIDE mène aux bibliothèques.
//!
//! Écart : la correction du moteur (« Essayer … », `SearchSuggestions`) n'est pas proposée.
use gpui::{AnyElement, Context, prelude::*};
use tentacle_gpui_kit::components::{Button, ButtonVariant, empty_part};
use tentacle_gpui_kit::{Icon, bench, i18n, route};

use super::LibraryPage;

impl LibraryPage {
    /// L'état vide de la grille ; `name` : la bibliothèque (« Films »).
    pub(super) fn empty(&self, name: &str, cx: &mut Context<Self>) -> AnyElement {
        let query = self.state.search.trim().to_owned();
        let said = if !query.is_empty() {
            let everywhere = query.clone();
            let search = Button::new("library.empty.everywhere", i18n::tr("common:searchEverywhere"))
                .icon(Icon::MagnifyingGlass)
                .variant(ButtonVariant::Solid)
                .on_click(move |_, window, cx| crate::search::palette::open_with(&everywhere, window, cx));
            let reset = Button::new("library.empty.reset", i18n::tr("common:resetSearchAndFilters"))
                .on_click(cx.listener(|page, _, window, cx| page.reset_all(window, cx)));
            let words = i18n::tr_with("common:noResultsFor", &[("query", query), ("name", name.to_owned())]);
            empty_part(words, None, [search.into_any_element(), reset.into_any_element()])
        } else if self.narrowed() {
            let reset = Button::new("library.empty.reset", i18n::tr("common:resetFilters"))
                .variant(ButtonVariant::Solid)
                .on_click(cx.listener(|page, _, window, cx| page.reset_all(window, cx)));
            empty_part(
                i18n::tr("library:emptyFilteredTitle"),
                Some(i18n::tr("library:emptyFilteredHint").into()),
                [reset.into_any_element()],
            )
        } else {
            let browse = Button::new("library.empty.browse", i18n::tr("common:browseLibraries"))
                .variant(ButtonVariant::Solid)
                .on_click(|_, _, cx| route::navigate("/", cx));
            empty_part(
                i18n::tr("library:emptyTitle"),
                Some(i18n::tr("library:emptyHint").into()),
                [browse.into_any_element()],
            )
        };
        said.relative()
            .children(bench::probe("library.empty"))
            .into_any_element()
    }

    /// Recherche ET filtres retirés : la barre vide son champ, la grille repart à son signal.
    fn reset_all(&mut self, window: &mut gpui::Window, cx: &mut Context<Self>) {
        self.bar.update(cx, |bar, cx| bar.reset_all(window, cx));
    }
}
