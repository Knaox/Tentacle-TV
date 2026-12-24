//! La BARRE D'AJOUT — `SharedListAddBar.tsx` du web : une pilule flottante en bas, montée
//! seulement quand elle sert (des titres cochés, ou l'ajout tout juste fait). Elle dit où partent
//! les titres : Ma liste pour une liste partagée, les favoris pour des titres likés.
use gpui::{AnyElement, Context, IntoElement, ParentElement, px};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, float_bar};
use tentacle_gpui_kit::{i18n, t};

use super::SharePage;

pub fn bar(count: usize, adding: bool, added: bool, likes: bool, cx: &mut Context<SharePage>) -> Option<AnyElement> {
    if count == 0 && !added {
        return None;
    }
    let status = if added && count == 0 {
        i18n::tr(if likes {
            "share:addedFavorites"
        } else {
            "share:addedWatchlist"
        })
    } else {
        i18n::tr_with("share:selectedCount", &[("count", count.to_string())])
    };
    let label = if adding {
        t!("share:adding")
    } else if likes {
        t!("share:addToFavorites")
    } else {
        t!("share:addToWatchlist")
    };
    let add = Button::new("share-add", label)
        .variant(ButtonVariant::Play)
        .size(ButtonSize::Small)
        .disabled(adding || count == 0)
        .on_click(cx.listener(move |page, _, _, cx| page.add(likes, cx)));
    let bar = float_bar::bar("share-add-bar")
        .child(float_bar::count(status))
        .child(add);
    Some(float_bar::at_foot(px(24.0), bar).into_any_element())
}
