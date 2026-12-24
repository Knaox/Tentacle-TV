//! Le cœur d'un album, d'un artiste ou d'une playlist dans sa tête — `collections/ShelfHeartButton.tsx` : 48,
//! rond, survol `--fill-subtle`, cœur de 24 (plein à la teinte franche, sinon au trait, secondaire). Absent
//! face à un serveur qui ne garde pas les favoris de la bibliothèque.

use gpui::{AnyElement, App, SharedString, prelude::*};
use tentacle_gpui_kit::icons::Icon;
use tentacle_gpui_kit::t;

use super::collection_header::round;
use crate::data::shelves;

pub fn shelf_heart(section: &'static str, jellyfin_id: Option<&str>, cx: &mut App) -> Option<AnyElement> {
    let jellyfin_id = jellyfin_id?.to_owned();
    let favorite = shelves::favorite(section, &jellyfin_id, cx)?;
    let label = t!(if favorite {
        "musicFavorites:actions.unfavorite"
    } else {
        "musicFavorites:actions.favorite"
    });
    let glyph = if favorite { Icon::HeartFill } else { Icon::Heart };
    let id = SharedString::from(format!("octave-shelf-heart-{jellyfin_id}"));
    Some(
        round(id, glyph, label)
            .on(favorite)
            .on_click(move |_, _, cx| shelves::toggle(section, jellyfin_id.clone(), !favorite, cx))
            .into_any_element(),
    )
}
