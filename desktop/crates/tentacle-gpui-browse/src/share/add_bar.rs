//! La BARRE D'AJOUT — `SharedListAddBar.tsx` du web : une pilule flottante en bas, montée
//! seulement quand elle sert (des titres cochés, ou l'ajout tout juste fait). Elle dit où partent
//! les titres : Ma liste pour une liste partagée, les favoris pour des titres likés.
use gpui::{AnyElement, Context, div, prelude::*, px};
use tentacle_gpui_kit::components::{Button, ButtonVariant};
use tentacle_gpui_kit::theme::{self, WEIGHT_MEDIUM};
use tentacle_gpui_kit::{i18n, t};

use super::SharePage;

pub fn bar(count: usize, adding: bool, added: bool, likes: bool, cx: &mut Context<SharePage>) -> Option<AnyElement> {
    if count == 0 && !added {
        return None;
    }
    let p = theme::palette();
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
    Some(
        div()
            .absolute()
            .left_0()
            .right_0()
            .bottom(px(20.0))
            .flex()
            .justify_center()
            .child(
                div()
                    .id("share-add-bar")
                    .flex()
                    .items_center()
                    .gap(px(16.0))
                    .py(px(8.0))
                    .pl(px(20.0))
                    .pr(px(8.0))
                    .rounded(theme::RADIUS_PILL)
                    .border_1()
                    .border_color(p.border_strong)
                    .bg(p.surface_toolbar)
                    .shadow(theme::box_shadow(theme::shadows().shadow_edge))
                    .child(
                        div()
                            .text_size(px(14.0))
                            .font_weight(WEIGHT_MEDIUM)
                            .text_color(p.text_secondary)
                            .child(status),
                    )
                    .child(
                        Button::new("share-add", label)
                            .variant(ButtonVariant::Play)
                            .disabled(adding || count == 0)
                            .on_click(cx.listener(move |page, _, _, cx| page.add(likes, cx))),
                    ),
            )
            .into_any_element(),
    )
}
