//! Les deux CHOIX exclusifs d'une barre d'onglets qui ne sont pas les onglets d'une page, dessinés comme partout dans
//! l'app : `segmented`, la pilule à segments (le choisi s'inverse), avec icônes et comptes ; `pills`, des puces séparées
//! et leur compte (les états d'une liste).
//!
//! Un clic change la clé et relit (comme un onglet) ; un survol tenu précharge la vue.
use std::collections::BTreeMap;

use gpui::{Context, Div, div, prelude::*, px};
use tentacle_client::{ViewBadge, ViewTab};
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{bench, icon};

use crate::look;
use crate::pane::Pane;

/// Un badge d'onglet « ! » (ou vide) : un POINT de son ton après le libellé (« Services • ») —
/// une alerte, pas un compte. `None` : un vrai compte, écrit.
pub(super) fn tab_mark(badge: &ViewBadge) -> Option<Div> {
    let label = badge.label.trim();
    (label.is_empty() || label == "!").then(|| {
        div()
            .flex_none()
            .size(px(7.0))
            .rounded(theme::RADIUS_PILL)
            .bg(crate::look::tone(badge.tone).strong)
    })
}

impl Pane {
    /// Le geste commun d'un choix : changer la clé (et relire), précharger au survol ; son habit : choisi, il s'inverse.
    fn choice_item(
        &self,
        key: &str,
        index: usize,
        param: &str,
        tab: &ViewTab,
        on: bool,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        let p = theme::palette();
        let (click_param, click_value) = (param.to_owned(), tab.value.clone());
        let (hover_param, hover_value) = (param.to_owned(), tab.value.clone());
        let ink = if on { p.cta_primary_fg } else { p.text_secondary };
        let glyph = tab
            .icon
            .as_deref()
            .and_then(look::glyph)
            .map(|glyph| icon(glyph, px(16.0), ink));
        let count = tab
            .badge
            .as_ref()
            .map(|badge| tab_mark(badge).unwrap_or_else(|| div().opacity(0.62).child(badge.label.clone())));
        div()
            .id(look::id(key, &format!("choice-{index}")))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .gap(px(7.0))
            .rounded(theme::RADIUS_PILL)
            .text_size(px(13.5))
            .line_height(px(18.0))
            .font_weight(WEIGHT_SEMIBOLD)
            .text_color(ink)
            .whitespace_nowrap()
            .cursor_pointer()
            .children(bench::probe(format!("ext.tab.{}", tab.value)))
            .children(glyph)
            .child(tab.label.clone())
            .children(count)
            .when(on, |item| item.bg(p.cta_primary_bg))
            .on_hover(cx.listener(move |pane, hovered: &bool, _, cx| {
                pane.warm_tab(&hover_param, &hover_value, *hovered, cx);
            }))
            .on_click(cx.listener(move |pane, _, _, cx| {
                let set = BTreeMap::from([(click_param.clone(), click_value.clone())]);
                pane.restate(set, cx);
            }))
    }

    pub(super) fn segmented_bar(
        &mut self,
        key: &str,
        param: &str,
        tabs: &[ViewTab],
        current: Option<&str>,
        cx: &mut Context<Self>,
    ) -> Div {
        let p = theme::palette();
        let mut bar = div()
            .flex()
            .flex_none()
            .items_center()
            .p(px(3.0))
            .rounded(theme::RADIUS_PILL)
            .bg(p.fill_subtle);
        for (index, tab) in tabs.iter().enumerate() {
            let on = current == Some(tab.value.as_str());
            bar = bar.child(
                self.choice_item(key, index, param, tab, on, cx)
                    .h(px(34.0))
                    .px(px(15.0))
                    .when(!on, |item| item.hover(move |style| style.text_color(p.text_primary))),
            );
        }
        bar
    }

    pub(super) fn pills_bar(
        &mut self,
        key: &str,
        param: &str,
        tabs: &[ViewTab],
        current: Option<&str>,
        cx: &mut Context<Self>,
    ) -> Div {
        let p = theme::palette();
        let mut row = div().flex().flex_wrap().items_center().gap(px(8.0));
        for (index, tab) in tabs.iter().enumerate() {
            let on = current == Some(tab.value.as_str());
            row = row.child(
                self.choice_item(key, index, param, tab, on, cx)
                    .h(px(36.0))
                    .px(px(15.0))
                    .when(!on, |item| {
                        item.bg(p.fill_subtle)
                            .hover(move |style| style.bg(p.fill_soft).text_color(p.text_primary))
                    }),
            );
        }
        row
    }
}
