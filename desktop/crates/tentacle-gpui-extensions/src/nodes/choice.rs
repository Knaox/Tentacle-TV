//! Les deux CHOIX exclusifs d'une barre d'onglets qui ne sont pas des onglets soulignés :
//! - `segmented` — le sélecteur segmenté de la référence (`Segmented.tsx` de l'extension de demandes) :
//!   une pilule `fill-subtle` cerclée, le segment choisi SOULEVÉ (surface claire, ombre courte, anneau),
//!   son icône à l'accent ; 40 de haut avec des icônes (le catalogue), 36 sans (`size="sm"`) ;
//! - `pills` — des PASTILLES séparées (`pill()` de la référence : les états de « Mes demandes » et leur
//!   compte) : 36 de haut, 13 demi-gras, la choisie lavée de marque, anneau de marque, texte clair.
//!
//! Un clic change la clé et relit (comme un onglet) ; un survol tenu précharge la vue.
use std::collections::BTreeMap;

use gpui::{Context, Div, Rgba, div, prelude::*, px};
use tentacle_client::{ViewBadge, ViewTab};
use tentacle_gpui_kit::theme::{self, ThemeMode, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{bench, icon};

use crate::look;
use crate::pane::Pane;

/// Le segment SOULEVÉ (`--vg-raised`, `--vg-raised-ring`) : blanc à 13 % en sombre, blanc en clair.
fn raised() -> (Rgba, Rgba) {
    match theme::mode() {
        ThemeMode::Light => (rgba(1.0, 1.0, 1.0, 1.0), rgba(0.0, 0.0, 0.0, 0.10)),
        _ => (rgba(1.0, 1.0, 1.0, 0.13), rgba(1.0, 1.0, 1.0, 0.14)),
    }
}

/// Un badge d'onglet « ! » (ou vide) : un POINT de son ton après le libellé (« Services • » de la référence) —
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

const fn rgba(r: f32, g: f32, b: f32, a: f32) -> Rgba {
    Rgba { r, g, b, a }
}

impl Pane {
    /// Le geste commun d'un choix : changer la clé (et relire), précharger au survol.
    fn choice_item(
        &self,
        key: &str,
        index: usize,
        param: &str,
        tab: &ViewTab,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        let (click_param, click_value) = (param.to_owned(), tab.value.clone());
        let (hover_param, hover_value) = (param.to_owned(), tab.value.clone());
        div()
            .id(look::id(key, &format!("choice-{index}")))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .rounded(theme::RADIUS_PILL)
            .font_weight(WEIGHT_SEMIBOLD)
            .whitespace_nowrap()
            .cursor_pointer()
            .children(bench::probe(format!("ext.tab.{}", tab.value)))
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
        let (raised, ring) = raised();
        // `md` (40, px-4, 14) quand les segments portent une icône — le catalogue —, sinon `sm` (36, px-3, 13).
        let large = tabs.iter().any(|tab| tab.icon.is_some());
        let (height, pad, size) = if large { (40.0, 16.0, 14.0) } else { (36.0, 12.0, 13.0) };
        let mut bar = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(4.0))
            .p(px(4.0))
            .rounded(theme::RADIUS_PILL)
            .bg(p.fill_subtle)
            .border_1()
            .border_color(p.border_subtle);
        for (index, tab) in tabs.iter().enumerate() {
            let on = current == Some(tab.value.as_str());
            let glyph = tab
                .icon
                .as_deref()
                .and_then(look::glyph)
                .map(|glyph| icon(glyph, px(16.0), if on { p.brand_light } else { p.text_tertiary }));
            // Un compte (« En cours 1 ») : en ligne, chiffres tabulaires, un peu effacé.
            let count = tab
                .badge
                .as_ref()
                .map(|badge| tab_mark(badge).unwrap_or_else(|| div().opacity(0.7).child(badge.label.clone())));
            let item = self
                .choice_item(key, index, param, tab, cx)
                .h(px(height))
                .px(px(pad))
                .gap(px(6.0))
                .text_size(px(size))
                .children(glyph)
                .child(tab.label.clone())
                .children(count);
            bar = bar.child(if on {
                item.bg(raised)
                    .border_1()
                    .border_color(ring)
                    .shadow(theme::elev_1())
                    .text_color(p.text_primary)
            } else {
                item.text_color(p.text_tertiary)
                    .hover(move |style| style.text_color(p.text_primary))
            });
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
        let mut row = div().flex().flex_wrap().items_center().gap(px(8.0)).py(px(4.0));
        for (index, tab) in tabs.iter().enumerate() {
            let on = current == Some(tab.value.as_str());
            let glyph = tab
                .icon
                .as_deref()
                .and_then(look::glyph)
                .map(|glyph| icon(glyph, px(15.0), if on { p.brand_light } else { p.text_secondary }));
            let count = tab
                .badge
                .as_ref()
                .map(|badge| tab_mark(badge).unwrap_or_else(|| div().opacity(0.7).child(badge.label.clone())));
            let item = self
                .choice_item(key, index, param, tab, cx)
                .relative()
                .overflow_hidden()
                .min_h(px(36.0))
                .px(px(14.0))
                .gap(px(6.0))
                .text_size(px(13.0))
                .border_1();
            let item = if on {
                // Fond opaque `surface-2` + l'aplat de marque à 24 % (`BRAND_WASH`, SOUS le texte), anneau à 55 %.
                let wash = Rgba { a: 0.24, ..p.brand };
                let ring = Rgba { a: 0.55, ..p.brand };
                item.bg(p.surface_2)
                    .border_color(ring)
                    .text_color(p.brand_light)
                    .child(div().absolute().inset_0().rounded(theme::RADIUS_PILL).bg(wash))
            } else {
                item.bg(p.fill_subtle)
                    .border_color(p.border_subtle)
                    .text_color(p.text_secondary)
                    .hover(move |style| style.bg(p.fill_soft).text_color(p.text_primary))
            };
            row = row.child(item.children(glyph).child(tab.label.clone()).children(count));
        }
        row
    }
}
