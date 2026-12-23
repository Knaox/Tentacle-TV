//! « Perdu en mer. » : la page INTROUVABLE, qui remplit son parent. La coquille la pose seule dans la
//! fenêtre (une adresse que personne ne connaît) ; une page la pose à droite de la colonne (une
//! bibliothèque que Tentacle ne montre pas, ou qui n'existe plus). Le bouton de retour, là où il y a
//! une colonne, est celui de la coquille ; seule dans la fenêtre, la page a son second geste.
use gpui::{AnyElement, App, Div, Stateful, Window, prelude::*, px};

use super::trouble::{ALONE, BESIDE, Room, Trouble, scene};
use super::{Button, ButtonSize, ButtonVariant};
use crate::icons::Icon;
use crate::{i18n, page, route};

/// Le corps de « Page introuvable ».
pub fn not_found_body(window: &mut Window, cx: &mut App) -> Stateful<Div> {
    let home = Button::new("not-found-home", i18n::tr("mue:trouble.backHome"))
        .variant(ButtonVariant::Solid)
        .size(ButtonSize::Large)
        .icon(Icon::HouseFill)
        .on_click(|_, _, cx| route::navigate("/", cx));
    let mut actions: Vec<AnyElement> = vec![home.into_any_element()];
    // Seule dans la fenêtre, personne d'autre ne ramène à la page d'avant.
    if page::place().left == px(0.0) && route::can_go_back(cx) {
        actions.push(
            Button::new("not-found-back", i18n::tr("common:back"))
                .variant(ButtonVariant::Soft)
                .size(ButtonSize::Large)
                .icon(Icon::ArrowLeft)
                .on_click(|_, _, cx| {
                    if !route::back(cx) {
                        route::replace("/", cx);
                    }
                })
                .into_any_element(),
        );
    }
    let trouble = Trouble {
        title: i18n::tr("mue:trouble.lostAtSea").into(),
        lines: vec![i18n::tr("mue:trouble.noPage")],
        actions,
        below: None,
        dimmed: false,
    };
    let place = page::place();
    let alone = place.left == px(0.0);
    // Seule dans la fenêtre : `clamp(32px, 9vw, 150px)` ; sinon la marge des pages.
    let left = if alone {
        (window.viewport_size().width * 0.09).clamp(px(32.0), px(150.0))
    } else {
        page::PAD_LEFT
    };
    let size = page::bounds(window).size;
    let room = Room {
        left,
        width: size.width - left,
        height: size.height,
        gap: place.right,
        share: if alone { ALONE } else { BESIDE },
    };
    gpui::div()
        .id("not-found")
        .size_full()
        .overflow_hidden()
        // Rien ne défile ici : la barre de la page d'avant ne reste pas au bord.
        .track_scroll(&page::scroll(cx))
        .child(scene(trouble, room, window, cx))
}
