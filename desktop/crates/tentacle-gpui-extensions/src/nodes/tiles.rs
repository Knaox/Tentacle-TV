//! Les TUILES d'un bloc de gestes (`style: "tiles"`) : les entrées d'un hub — chacune prend sa
//! part de la largeur, son icône dans une boîte à l'accent, son libellé, son chevron. « En cours »
//! dans l'image du clic : l'anneau à la place du chevron.
use gpui::{Context, Div, div, prelude::*, px};
use tentacle_client::ViewAction;
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, bench, icon};

use super::buttons::label_of;
use crate::act::run_key;
use crate::look;
use crate::pane::Pane;
use crate::parts::spinner;

impl Pane {
    pub(super) fn action_tiles(&mut self, actions: &[ViewAction], scope: &str, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let mut row = div().w_full().flex().flex_wrap().gap(px(12.0));
        for action in actions {
            let busy = self.running.contains(&run_key(scope, &action.id));
            let (owned, scope_owned) = (action.clone(), scope.to_owned());
            let mut tile = div()
                .id(look::id(scope, &format!("tile-{}", action.id)))
                .relative()
                .flex_1()
                .min_w(px(200.0))
                .h(px(64.0))
                .px(px(14.0))
                .flex()
                .items_center()
                .gap(px(12.0))
                .rounded(theme::RADIUS_XL)
                .bg(p.fill_subtle)
                .border_1()
                .border_color(p.border_subtle)
                .children(bench::probe(format!("ext.action.{}", action.id)));
            if let Some(glyph) = look::action_glyph(action) {
                tile = tile.child(
                    div()
                        .flex_none()
                        .size(px(36.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(theme::RADIUS_MD)
                        .bg(p.accent_soft)
                        .child(icon(glyph, px(18.0), p.accent)),
                );
            }
            tile = tile.child(
                div()
                    .min_w_0()
                    .flex_1()
                    .truncate()
                    .text_size(px(15.0))
                    .font_weight(WEIGHT_SEMIBOLD)
                    .text_color(p.text_primary)
                    .child(label_of(action, None)),
            );
            tile = if busy {
                tile.child(spinner(
                    look::id(scope, &format!("tile-{}-ring", action.id)),
                    16.0,
                    p.text_secondary,
                ))
            } else {
                tile.child(icon(Icon::CaretRight, px(14.0), p.text_tertiary))
            };
            tile = if action.disabled {
                tile.opacity(0.5)
            } else if busy {
                tile
            } else {
                tile.cursor_pointer()
                    .hover(move |style| style.bg(p.fill_soft))
                    .on_click(cx.listener(move |pane, _, _, cx| {
                        pane.act(&owned, &scope_owned, Default::default(), None, cx);
                    }))
            };
            row = row.child(tile);
        }
        row
    }
}
