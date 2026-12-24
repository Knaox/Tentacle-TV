//! Les MENUS de la barre d'outils : le tri (et le bouton qui inverse son sens), les genres, les
//! plateformes (`PlatformMenu`).
use gpui::{ClickEvent, Context, Div, MouseButton, SharedString, div, prelude::*, px};
use tentacle_client::LibraryBrowseGesture;
use tentacle_gpui_kit::components::{ThemedInput, focus_on_press, menu, menu_separator};

use super::anchor::{Mark, anchored_menu, check_row};
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, bench, i18n, icon};

use super::toolbar::chip;
use super::{BrowseBar, OpenMenu};

/// Les tris offerts (`SORT_OPTIONS` du web) : le champ, son libellé, son sens d'origine.
const SORTS: [(&str, &str, &str); 4] = [
    ("DateCreated", "common:sortDateDesc", "Descending"),
    ("SortName", "common:sortTitleAsc", "Ascending"),
    ("ProductionYear", "common:sortYear", "Descending"),
    ("CommunityRating", "common:sortRatingDesc", "Descending"),
];

impl BrowseBar {
    /// Le tri : son bouton (le tri en cours), son menu, et le bouton qui inverse le sens.
    pub(super) fn sort_controls(&self, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let current = SORTS
            .iter()
            .find(|(by, ..)| *by == self.state.sort_by)
            .map_or_else(|| i18n::tr("common:sortBy"), |(_, key, _)| i18n::tr(key));
        let trigger = chip("library.sort", false)
            .on_click(Self::toggle_menu(OpenMenu::Sort, cx))
            .child(icon(Icon::ArrowsDownUp, px(14.0), p.text_primary))
            .child(current)
            .child(icon(Icon::CaretDown, px(12.0), p.text_secondary));
        let mut list = menu().w(px(260.0));
        for (by, key, order) in SORTS {
            let gestures = vec![
                LibraryBrowseGesture::SetSortBy { value: by.to_owned() },
                LibraryBrowseGesture::SetSortOrder {
                    value: order.to_owned(),
                },
            ];
            list = list.child(check_row(
                SharedString::from(format!("library.sort.{by}")),
                i18n::tr(key),
                Mark::Check,
                self.state.sort_by == by,
                cx.listener(move |bar, _: &ClickEvent, _, cx| {
                    bar.open_menu = None;
                    bar.apply(gestures.clone(), cx);
                }),
            ));
        }
        let descending = self.state.sort_order == "Descending";
        let flipped = if descending { "Ascending" } else { "Descending" };
        // Sous un séparateur, le sens du tri (REC-31) : la flèche du sens posé, un clic l'inverse.
        let order_row = div()
            .id("library.sort.order")
            .children(bench::probe("library.sort.order"))
            .w_full()
            .min_h(px(36.0))
            .px(px(10.0))
            .py(px(6.0))
            .flex()
            .items_center()
            .gap(px(10.0))
            .rounded(theme::RADIUS_MD)
            .text_size(px(14.0))
            .text_color(p.text_secondary)
            .cursor_pointer()
            .hover(move |style| style.bg(p.fill_soft).text_color(p.text_primary))
            .on_click(self.gesture(
                LibraryBrowseGesture::SetSortOrder {
                    value: flipped.to_owned(),
                },
                cx,
            ))
            .child(div().w(px(16.0)).flex_none().flex().justify_center().child(icon(
                if descending { Icon::ArrowDown } else { Icon::ArrowUp },
                px(15.0),
                p.text_secondary,
            )))
            .child(i18n::tr(if descending {
                "common:sortOrderDesc"
            } else {
                "common:sortOrderAsc"
            }));
        let list = list.child(menu_separator()).child(order_row);
        let order = div()
            .id("library.order")
            .relative()
            .children(bench::probe("library.order"))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(32.0))
            .rounded(theme::RADIUS_PILL)
            .bg(p.fill_soft)
            .hover(|style| style.bg(p.fill_strong))
            .cursor_pointer()
            .tooltip(tentacle_gpui_kit::cards::tip::text(i18n::tr("library:reverseOrder")))
            .on_click(self.gesture(
                LibraryBrowseGesture::SetSortOrder {
                    value: flipped.to_owned(),
                },
                cx,
            ))
            .child(icon(
                if descending {
                    Icon::SortDescending
                } else {
                    Icon::SortAscending
                },
                px(16.0),
                p.text_primary,
            ));
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(8.0))
            .child(
                div()
                    .px(px(4.0))
                    .text_size(px(13.0))
                    .line_height(px(19.5))
                    .font_weight(WEIGHT_SEMIBOLD)
                    .text_color(p.text_secondary)
                    // Rien tant que la grille n'a pas répondu : « 0 titre » mentirait.
                    .children(self.total.map(|total| {
                        // Un filtre posé : « 17 résultats » (`ResultCount`), sinon « 22 titres ».
                        let key = if self.narrowed {
                            "common:resultCount"
                        } else {
                            "library:titles"
                        };
                        i18n::tr_with(key, &[("count", total.to_string())])
                    })),
            )
            .child(anchored_menu(
                "library.sort.menu",
                self.open_menu == Some(OpenMenu::Sort),
                trigger,
                list,
                Self::close_menu(cx),
                self.anchor(OpenMenu::Sort),
                true,
            ))
            .child(order)
    }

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
        let mut list = div()
            .flex()
            .flex_col()
            .max_h(px(288.0))
            .id("library.genres.list")
            .overflow_y_scroll();
        // La recherche d'abord : ne restent que les genres qui contiennent la saisie, accents et casse
        // repliés (« ecole » trouve « École » : `normalizeSearch`).
        let fold = tentacle_client::search_text::normalize_search;
        let wanted = fold(self.genre_search.read(cx).value().as_ref());
        let shown: Vec<_> = genres
            .iter()
            .filter(|genre| wanted.is_empty() || fold(&genre.name).contains(&wanted))
            .collect();
        let p = theme::palette();
        let search = div()
            .mb(px(6.0))
            .h(px(36.0))
            .px(px(12.0))
            .flex()
            .items_center()
            .rounded(theme::RADIUS_MD)
            .bg(p.surface_2)
            .border_1()
            .border_color(p.border_subtle)
            .text_size(px(14.0))
            .cursor_text()
            .on_mouse_down(MouseButton::Left, focus_on_press(&self.genre_search))
            .child(ThemedInput::new(&self.genre_search));
        if shown.is_empty() {
            list = list.child(
                div()
                    .px(px(10.0))
                    .py(px(12.0))
                    .text_center()
                    .text_size(px(14.0))
                    .text_color(p.text_tertiary)
                    .child(i18n::tr("common:noResults")),
            );
        }
        for genre in shown {
            let id = genre.id.clone();
            list = list.child(check_row(
                SharedString::from(format!("library.genre.{id}")),
                genre.name.clone(),
                Mark::Box,
                picked.contains(&id),
                cx.listener(move |bar, _: &ClickEvent, _, cx| {
                    bar.apply(vec![LibraryBrowseGesture::ToggleGenre { id: id.clone() }], cx);
                }),
            ));
        }
        anchored_menu(
            "library.genres.menu",
            self.open_menu == Some(OpenMenu::Genres),
            trigger,
            menu().w(px(280.0)).child(search).child(list),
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
        let mut list = menu()
            .w(px(240.0))
            .max_h(px(300.0))
            .id("library.platforms.list")
            .overflow_y_scroll();
        for platform in &self.platforms {
            let id = platform.id;
            list = list.child(check_row(
                SharedString::from(format!("library.platform.{id}")),
                platform.name.clone(),
                Mark::Box,
                picked.contains(&id),
                cx.listener(move |bar, _: &ClickEvent, _, cx| {
                    bar.apply(vec![LibraryBrowseGesture::TogglePlatform { id }], cx);
                }),
            ));
        }
        anchored_menu(
            "library.platforms.menu",
            self.open_menu == Some(OpenMenu::Platforms),
            trigger,
            list,
            Self::close_menu(cx),
            self.anchor(OpenMenu::Platforms),
            false,
        )
    }
}
