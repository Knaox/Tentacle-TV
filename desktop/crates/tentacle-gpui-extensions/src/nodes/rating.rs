//! Le CURSEUR DE NOTE (`rating`) : les étoiles, la note écrite à côté (« 7/10 »), « Retirer la
//! note ». Cliquer un demi-cran pose la note : le `submit` part aussitôt avec `value` ; « Retirer »
//! envoie le `clear`.
use std::collections::BTreeMap;
use std::rc::Rc;

use gpui::{Context, Div, div, prelude::*, px};
use tentacle_client::ViewNode;
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant};
use tentacle_gpui_kit::t;
use tentacle_gpui_kit::theme::{self, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};

use crate::act::run_key;
use crate::fields::{number_value, shown_number};
use crate::look;
use crate::pane::Pane;
use crate::parts::spinner;
use crate::stars::{half_value, lit_halves, stars};

impl Pane {
    pub(super) fn rating_node(&mut self, key: &str, node: &ViewNode, cx: &mut Context<Self>) -> Div {
        let ViewNode::Rating {
            label,
            value,
            min,
            max,
            step,
            submit,
            clear,
        } = node
        else {
            return div();
        };
        let p = theme::palette();
        let (min, max, step) = (*min, *max, *step);
        let busy = self.running.contains(&run_key(key, &submit.id));
        let shown = self.ui.rating.get(key).copied().or(*value);
        let lit = shown.map_or(0, |shown| lit_halves(shown, max));
        let (aim_pane, aim_key) = (cx.weak_entity(), key.to_owned());
        let (pick_pane, pick_key, action) = (cx.weak_entity(), key.to_owned(), (**submit).clone());
        let row_stars = stars(
            key,
            lit,
            !busy,
            Rc::new(move |half, _, cx| {
                let _ = aim_pane.update(cx, |pane, cx| {
                    let aimed = half.map(|half| half_value(half, min, max, step));
                    let changed = match aimed {
                        Some(aimed) => pane.ui.rating.insert(aim_key.clone(), aimed) != Some(aimed),
                        None => pane.ui.rating.remove(&aim_key).is_some(),
                    };
                    if changed {
                        cx.notify();
                    }
                });
            }),
            Rc::new(move |half, _, cx| {
                let values = BTreeMap::from([("value".to_owned(), number_value(half_value(half, min, max, step)))]);
                let _ = pick_pane.update(cx, |pane, cx| pane.act(&action, &pick_key, values, None, cx));
            }),
        );
        let mut row = div().flex().items_center().gap(px(12.0)).child(row_stars);
        if busy {
            row = row.child(spinner(look::id(key, "ring"), 16.0, p.text_tertiary));
        }
        if let Some(shown) = shown {
            row = row.child(
                div()
                    .text_size(px(14.0))
                    .font_weight(WEIGHT_SEMIBOLD)
                    .text_color(p.text_primary)
                    .child(format!("{}/{}", shown_number(shown), shown_number(max))),
            );
        }
        if let (Some(clear), Some(_)) = (clear, value) {
            let (action, owner) = ((**clear).clone(), key.to_owned());
            row = row.child(
                Button::new(look::id(key, "clear"), t!("extensionViews:clearRating"))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Small)
                    .disabled(self.running.contains(&run_key(key, &clear.id)))
                    .on_click(cx.listener(move |pane, _, _, cx| {
                        pane.act(&action, &owner, Default::default(), None, cx);
                    })),
            );
        }
        let mut block = div().flex().flex_col().gap(px(8.0));
        if let Some(label) = label {
            block = block.child(
                div()
                    .text_size(px(13.0))
                    .font_weight(WEIGHT_MEDIUM)
                    .text_color(p.text_secondary)
                    .child(label.clone()),
            );
        }
        block.child(row)
    }
}
