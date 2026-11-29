//! La section « Pages » du panneau « Plus » (`PlusMenu.tsx`, `nav:pluginPages`) : les pages que les
//! ZONES ajoutent à la navigation (`kit::bar::pages` — celles des extensions, telles que chacune les
//! déclare). Une ligne par page : son icône, son libellé, et son épingle si l'appareil peut la
//! mettre dans la barre. La coquille ne sait rien de qui les fournit.
use gpui::{App, Div, SharedString, Stateful, WeakEntity, div, prelude::*, px};
use serde_json::json;
use tentacle_gpui_kit::bar::{self, BarPage};
use tentacle_gpui_kit::components::{ButtonSize, IconButton};
use tentacle_gpui_kit::icons::Icon;
use tentacle_gpui_kit::{route, theme};

use crate::more_panel::{go, menu_link, section_title};
use crate::top_nav::TopNav;

/// L'épingle d'une page : l'action nommée de la zone qui la fournit (aucune dépendance vers elle).
fn pin(page: &BarPage) -> IconButton {
    let (key, pinned) = (page.key.to_string(), page.in_bar);
    IconButton::new(
        SharedString::from(format!("nav-more-page-pin-{}", page.key)),
        if pinned { Icon::PushPinFill } else { Icon::PushPin },
    )
    .size(ButtonSize::Small)
    .on_click(move |_, _, cx| {
        let data = json!({ "key": key, "pin": !pinned });
        if let Ok(action) = cx.build_action("extensions::PinPage", Some(data)) {
            // Envoyée APRÈS le clic : dans un `on_click`, la propagation repartirait.
            cx.defer(move |cx| cx.dispatch_action(action.as_ref()));
        }
    })
}

/// La section, ou rien quand aucune zone n'ajoute de page.
pub(crate) fn section(nav: &WeakEntity<TopNav>, cx: &App) -> Option<Div> {
    let pages = bar::pages(cx);
    if pages.is_empty() {
        return None;
    }
    let p = theme::palette();
    let current = route::current(cx).path;
    let rows = pages.iter().map(|page| {
        let link = menu_link(
            SharedString::from(format!("nav-more-page-{}", page.key)),
            page.icon,
            page.label.to_string(),
            current == page.path,
        )
        .flex_1()
        .min_w_0()
        .on_click(go(nav, page.path.clone()));
        div()
            .flex()
            .items_center()
            .gap(px(4.0))
            .child(link)
            .children(page.pinnable.then(|| pin(page)))
    });
    Some(
        div()
            .mt(px(16.0))
            .pt(px(16.0))
            .border_t_1()
            .border_color(p.border_subtle)
            .child(section_title("nav:pluginPages"))
            .children(rows),
    )
}

/// Le préfixe de la clé d'un onglet de page ajoutée.
const TAB_PREFIX: &str = "tab-page-";

/// Les onglets des pages que les zones mettent dans la BARRE : (clé, libellé, adresse). Hors ligne :
/// aucun (les extensions vivent sur le serveur).
pub(crate) fn bar_tabs(offline: bool, cx: &App) -> Vec<(SharedString, SharedString, String)> {
    if offline {
        return Vec::new();
    }
    bar::pages(cx)
        .into_iter()
        .filter(|page| page.in_bar)
        .map(|page| {
            (
                SharedString::from(format!("{TAB_PREFIX}{}", page.key)),
                page.label,
                page.path,
            )
        })
        .collect()
}

/// L'onglet d'une page ajoutée la PRÉCHARGE au survol (l'action nommée de la zone qui la fournit) ;
/// tout autre onglet est rendu tel quel.
pub(crate) fn warming(tab: Stateful<Div>, key: &SharedString, address: &str) -> Stateful<Div> {
    if !key.starts_with(TAB_PREFIX) {
        return tab;
    }
    let nav = address.to_owned();
    tab.on_hover(move |hovered, _, cx| {
        let data = json!({ "nav": nav });
        if let (true, Ok(action)) = (*hovered, cx.build_action("extensions::Warm", Some(data))) {
            cx.dispatch_action(action.as_ref());
        }
    })
}
