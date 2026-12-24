//! LA BARRE D'ONGLETS ACCROCHÉE (`tabs.sticky`) : passée au bord haut de la page, elle se redessine sur une plaque de
//! verre, en pilules ; la sonde dit sa place dans le contenu défilé, la pile décide au défilement de chaque image.
use gpui::{Context, Div, canvas, div, prelude::*, px};
use tentacle_client::ViewNode;
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};

use super::tabs::BAR;
use crate::pane::Pane;

/// Le bas de la barre accrochée, dans la fenêtre.
const PINNED_BOTTOM: f32 = crate::stack::PINNED_TOP + 48.0;

impl Pane {
    /// La sonde d'une barre accrochée : sa place dans le CONTENU défilé (sa distance au bord haut de
    /// la fenêtre de défilement, défilement compris). La pile en tire, à chaque rendu et au
    /// défilement de CETTE image, si la barre est passée au bord (`sticky_pinned`) ; on ne prévient
    /// la pile que si la mise en page a bougé sans défilement (jamais à chaque image).
    pub(super) fn sticky_probe(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let (me, offset, was) = (cx.weak_entity(), self.ui.sticky_offset.clone(), self.ui.sticky_pinned);
        let bottom = self.ui.sticky_bottom.clone();
        let handle = self.stack.upgrade().map(|stack| stack.read(cx).scroll_handle());
        canvas(
            move |bounds, window, cx| {
                // Le bord haut de la fenêtre de défilement : le masque que pose le conteneur qui défile.
                let edge = window.content_mask().bounds.origin.y;
                let top = handle.as_ref().map_or(0.0, |handle| -f32::from(handle.offset().y));
                let at = f32::from(bounds.origin.y - edge) + top;
                offset.set(Some(at));
                // Accrochée, la pile la redessine au bord de la fenêtre de défilement : son bas y est.
                bottom.set(Some(f32::from(bounds.origin.y.max(edge) + bounds.size.height)));
                if sticky_pinned(top, Some(at)) != was {
                    cx.defer(move |cx| {
                        let _ = me.update(cx, |pane, cx| {
                            let _ = pane.stack.update(cx, |_, cx| cx.notify());
                        });
                    });
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }

    /// La barre accrochée, dessinée par la pile au bord haut de sa fenêtre de défilement (la même, sur
    /// le fond de la page), si le défilement `scroll_top` l'y a menée.
    pub(crate) fn pinned_tabs(&mut self, scroll_top: f32, cx: &mut Context<Self>) -> Option<Div> {
        let at = self.ui.sticky_offset.get();
        self.ui.sticky_pinned = sticky_pinned(scroll_top, at);
        // La page portée ne relève plus sa barre en défilant : son bas se redit ici.
        let bottom = at.map(|at| {
            if self.ui.sticky_pinned {
                PINNED_BOTTOM
            } else {
                at - scroll_top + BAR
            }
        });
        self.ui.sticky_bottom.set(bottom);
        if !self.ui.sticky_pinned {
            return None;
        }
        let (key, node) = self.ui.sticky.clone()?;
        let ViewNode::Tabs {
            param, selected, tabs, ..
        } = &node
        else {
            return None;
        };
        let current = match &self.wanted {
            Some(wanted) if self.touched.iter().any(|touched| touched == param) => wanted.get(param).cloned(),
            _ => selected.clone(),
        };
        let p = theme::palette();
        let mut bar = div().flex().items_center().gap(px(2.0));
        for (index, tab) in tabs.iter().enumerate() {
            let on = current.as_deref() == Some(tab.value.as_str());
            let (ground, ink) = if on {
                (Some(p.cta_primary_bg), p.cta_primary_fg)
            } else {
                (None, p.text_secondary)
            };
            let item = self
                .tab_item(&format!("{key}-pinned"), index, param, tab, cx)
                .h(px(40.0))
                .px(px(17.0))
                .flex()
                .items_center()
                .rounded(theme::RADIUS_PILL)
                .text_size(px(14.0))
                .font_weight(WEIGHT_SEMIBOLD)
                .text_color(ink)
                .when_some(ground, |item, ground| item.bg(ground))
                .when(!on, |item| item.hover(move |style| style.text_color(p.text_primary)))
                .child(tab.label.clone());
            bar = bar.child(item);
        }
        Some(bar)
    }
}

/// La barre d'onglets est-elle passée au bord haut de la fenêtre de défilement ? (`position: sticky`
/// de la référence : dès que le défilement dépasse sa place dans le contenu.) PUR, testé.
pub(crate) fn sticky_pinned(scroll_top: f32, offset: Option<f32>) -> bool {
    offset.is_some_and(|offset| scroll_top > offset)
}

#[cfg(test)]
mod tests {
    use super::sticky_pinned;

    #[test]
    fn la_barre_s_accroche_des_qu_elle_passe_le_bord() {
        assert!(!sticky_pinned(500.0, None));
        assert!(!sticky_pinned(0.0, Some(192.0)));
        assert!(!sticky_pinned(192.0, Some(192.0)));
        assert!(sticky_pinned(192.5, Some(192.0)));
    }
}
