//! Les MENUS du tiroir des filtres : les genres, les plateformes (`PlatformMenu`).
use gpui::{AnyElement, ClickEvent, Context, Div, SharedString, div, prelude::*, px};
use tentacle_client::LibraryBrowseGesture;
use tentacle_gpui_kit::components::{Field, menu, scroll_rows};

use super::anchor::{anchored_menu, check_row};
use tentacle_gpui_kit::i18n;
use tentacle_gpui_kit::theme;

use super::{BrowseBar, OpenMenu};

impl BrowseBar {
    /// Le menu des genres : une case par genre de la bibliothèque.
    pub(super) fn genres_menu(&self, cx: &mut Context<Self>) -> Div {
        let genres = self.genres.clone();
        let picked = &self.state.genre_ids;
        let label = match picked.as_slice() {
            [] => i18n::tr("common:genres"),
            [one] => genres
                .iter()
                .find(|genre| &genre.id == one)
                .map_or_else(|| i18n::tr("common:genres"), |genre| genre.name.clone()),
            many => format!("{} · {}", i18n::tr("common:genres"), many.len()),
        };
        let clear: Vec<_> = picked
            .iter()
            .map(|id| LibraryBrowseGesture::ToggleGenre { id: id.clone() })
            .collect();
        let value = (!picked.is_empty()).then_some(label);
        let trigger = self.filter_chip(
            "library.genres",
            OpenMenu::Genres,
            i18n::tr("common:genres"),
            value,
            clear,
            cx,
        );
        let mut list: Vec<AnyElement> = Vec::new();
        // La recherche d'abord : ne restent que les genres qui contiennent la saisie, accents et casse
        // repliés (« ecole » trouve « École » : `normalizeSearch`).
        let fold = tentacle_client::search_text::normalize_search;
        let wanted = fold(self.genre_search.read(cx).value().as_ref());
        let shown: Vec<_> = genres
            .iter()
            .filter(|genre| wanted.is_empty() || fold(&genre.name).contains(&wanted))
            .collect();
        let search = div().mb(px(6.0)).child(Field::new(&self.genre_search).compact());
        if shown.is_empty() {
            list.push(
                div()
                    .px(px(10.0))
                    .py(px(12.0))
                    .text_center()
                    .text_size(px(15.0))
                    .text_color(theme::palette().text_tertiary)
                    .child(i18n::tr("common:noResults"))
                    .into_any_element(),
            );
        }
        for genre in shown {
            let id = genre.id.clone();
            list.push(
                check_row(
                    SharedString::from(format!("library.genre.{id}")),
                    genre.name.clone(),
                    picked.contains(&id),
                    cx.listener(move |bar, _: &ClickEvent, _, cx| {
                        bar.apply(vec![LibraryBrowseGesture::ToggleGenre { id: id.clone() }], cx);
                    }),
                )
                .into_any_element(),
            );
        }
        anchored_menu(
            "library.genres.menu",
            self.open_menu == Some(OpenMenu::Genres),
            trigger,
            menu()
                .w(px(280.0))
                .child(search)
                .child(scroll_rows("library.genres.list", 304.0, list)),
            Self::close_menu(cx),
            self.anchor(OpenMenu::Genres),
            false,
        )
    }

    /// « Plateformes » : une case par plateforme (l'ordre de `PLATFORMS`).
    pub(super) fn platforms_menu(&self, cx: &mut Context<Self>) -> Div {
        let picked = &self.state.platform_ids;
        let value = match picked.as_slice() {
            [] => None,
            [one] => Some(
                self.platforms
                    .iter()
                    .find(|platform| platform.id == *one)
                    .map_or_else(|| i18n::tr("common:platforms"), |platform| platform.name.clone()),
            ),
            many => Some(format!("{} · {}", i18n::tr("common:platforms"), many.len())),
        };
        let clear: Vec<_> = picked
            .iter()
            .map(|id| LibraryBrowseGesture::TogglePlatform { id: *id })
            .collect();
        let trigger = self.filter_chip(
            "library.platforms",
            OpenMenu::Platforms,
            i18n::tr("common:platforms"),
            value,
            clear,
            cx,
        );
        let mut list: Vec<AnyElement> = Vec::new();
        for platform in &self.platforms {
            let id = platform.id;
            list.push(
                check_row(
                    SharedString::from(format!("library.platform.{id}")),
                    platform.name.clone(),
                    picked.contains(&id),
                    cx.listener(move |bar, _: &ClickEvent, _, cx| {
                        bar.apply(vec![LibraryBrowseGesture::TogglePlatform { id }], cx);
                    }),
                )
                .into_any_element(),
            );
        }
        anchored_menu(
            "library.platforms.menu",
            self.open_menu == Some(OpenMenu::Platforms),
            trigger,
            menu().w(px(240.0)).children(list),
            Self::close_menu(cx),
            self.anchor(OpenMenu::Platforms),
            false,
        )
    }
}
