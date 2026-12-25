//! L'accueil qui n'a rien d'autre à montrer : injoignable, sans contenu, ou sans une seule bibliothèque.
use gpui::{AnyElement, IntoElement, Window, div, prelude::*};
use tentacle_client::{HomePageModel, HomePageState};
use tentacle_gpui_kit::engine::Loadable;
use tentacle_gpui_kit::{components, i18n, page, rail};

use super::TOP;

/// Ce que la page entière dit à la place de ses rangées ; `None` : elle les montre, ou les attend.
pub(super) fn of(state: &Loadable<HomePageModel>, window: &Window) -> Option<AnyElement> {
    let said = match state {
        Loadable::Failed(refused) => {
            components::error_state(i18n::tr("common:contentErrorTitle"), refused).into_any_element()
        }
        Loadable::Ready(HomePageModel {
            state: HomePageState::Unavailable,
            ..
        }) => components::empty_state(
            i18n::tr("common:contentErrorTitle"),
            i18n::tr("common:contentErrorMessage"),
        )
        .into_any_element(),
        Loadable::Ready(HomePageModel {
            state: HomePageState::EmptyLibraries,
            ..
        }) => components::empty_state(i18n::tr("common:emptyHomeTitle"), i18n::tr("common:emptyHomeHint"))
            .into_any_element(),
        _ => return None,
    };
    let middle = div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .min_h(page::height(window) - TOP * 2.0)
        .pl(rail::GUTTER_LEFT)
        .pr(rail::GUTTER_RIGHT)
        .child(said);
    let placed = div().pl(page::bleed()).pr(page::bleed_right()).pt(TOP).child(middle);
    Some(placed.into_any_element())
}
