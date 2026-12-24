//! Ce qui se lit SOUS une affiche du mur des arrivées : ses phrases, et son détail dépliable.
use gpui::{Context, Div, div, prelude::*, px};
use tentacle_client::ViewListItem;
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, icon, t};

use crate::look;
use crate::pane::Pane;

/// Les phrases sous une affiche, de la plus utile à la moins utile, trois au plus : ce qu'il reste, où il en est, ce
/// que c'est. PUR, testé.
pub(super) fn lines_of(item: &ViewListItem) -> Vec<String> {
    let progress = item.progress.as_ref().and_then(|progress| progress.label.clone());
    let text = item.text.clone().filter(|text| !text.contains('\n'));
    let next = item.journey.as_ref().and_then(|journey| journey.hint.clone());
    let mut lines: Vec<String> = [next, text, progress, item.subtitle.clone()]
        .into_iter()
        .flatten()
        .collect();
    lines.extend(item.meta.iter().cloned());
    lines.dedup();
    lines.truncate(3);
    lines
}

impl Pane {
    /// Le détail (les saisons d'une série) : replié sous l'affiche, une ligne l'ouvre.
    pub(super) fn arrival_detail(
        &mut self,
        item: &ViewListItem,
        scope: &str,
        window: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let p = theme::palette();
        let open = self.ui.expanded.contains(scope);
        let toggle = scope.to_owned();
        let head = div()
            .id(look::id(scope, "fold"))
            .mt(px(6.0))
            .flex()
            .items_center()
            .gap(px(5.0))
            .text_size(px(13.0))
            .font_weight(WEIGHT_SEMIBOLD)
            .text_color(p.accent)
            .cursor_pointer()
            .child(if open {
                t!("extensionViews:readLess")
            } else {
                t!("extensionViews:total", count = item.detail.len())
            })
            .child(icon(
                if open { Icon::CaretUp } else { Icon::CaretDown },
                px(12.0),
                p.accent,
            ))
            .on_click(cx.listener(move |pane, _, _, cx| {
                cx.stop_propagation();
                if !pane.ui.expanded.remove(&toggle) {
                    pane.ui.expanded.insert(toggle.clone());
                }
                cx.notify();
            }));
        let detail = open.then(|| {
            div().mt(px(8.0)).flex().flex_col().gap(px(10.0)).children(self.nodes(
                &item.detail,
                &format!("{scope}.d"),
                0,
                window,
                cx,
            ))
        });
        div().w_full().child(head).children(detail)
    }
}
