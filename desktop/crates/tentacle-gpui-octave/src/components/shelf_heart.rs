//! Le cœur d'un album, d'un artiste ou d'une playlist dans sa tête — `collections/ShelfHeartButton.tsx` : 48,
//! rond, survol `--fill-subtle`, cœur de 24 (plein à la teinte franche, sinon au trait, secondaire). Absent
//! face à un serveur qui ne garde pas les favoris de la bibliothèque.

use gpui::{AnyElement, App, SharedString, div, prelude::*, px};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::{components, t, theme};

use crate::data::shelves;
use crate::theme as oc;

pub fn shelf_heart(section: &'static str, jellyfin_id: Option<&str>, cx: &mut App) -> Option<AnyElement> {
    let jellyfin_id = jellyfin_id?.to_owned();
    let favorite = shelves::favorite(section, &jellyfin_id, cx)?;
    let p = theme::palette();
    let label = t!(if favorite {
        "musicFavorites:actions.unfavorite"
    } else {
        "musicFavorites:actions.favorite"
    });
    let id = SharedString::from(format!("octave-shelf-heart-{jellyfin_id}"));
    let group = id.clone();
    let glyph = icon(
        if favorite { Icon::HeartFill } else { Icon::Heart },
        px(24.0),
        if favorite {
            oc::palette().accent
        } else {
            p.text_secondary
        },
    );
    let glyph = if favorite {
        glyph
    } else {
        glyph.group_hover(group.clone(), move |style| style.text_color(p.text_primary))
    };
    Some(
        div()
            .id(id)
            .group(group)
            .flex()
            .size_12()
            .flex_none()
            .items_center()
            .justify_center()
            .rounded_full()
            .cursor_pointer()
            .hover(move |style| style.bg(p.fill_subtle))
            .tooltip(components::tip(label))
            .child(glyph)
            .on_click(move |_, _, cx| shelves::toggle(section, jellyfin_id.clone(), !favorite, cx))
            .into_any_element(),
    )
}
