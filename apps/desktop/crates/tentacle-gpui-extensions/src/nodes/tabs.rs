//! Les ONGLETS : une clé de l'état de la vue. Cliquer en change la valeur et relit ; l'onglet
//! cliqué s'allume DANS L'IMAGE du clic (avant la réponse), sa vue vient du cache si elle y est.
//! Survoler un onglet un instant PRÉCHARGE sa vue : le clic qui suit n'attend rien.
//!
//! Trois habits : `tabs` — les grands onglets d'une page, dans la police des titres ; accrochés au défilement, ils se
//! serrent en un segmenté sur leur plaque — ; `segmented` et `pills` — `choice.rs`.
use std::collections::BTreeMap;
use std::time::Duration;

use gpui::{Context, Div, Pixels, Stateful, canvas, div, prelude::*, px};
use tentacle_client::{ViewFieldKind, ViewNode, ViewTab, ViewTabsStyle};
use tentacle_gpui_kit::theme::{self, WEIGHT_BOLD, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{bench, icon};

use crate::ask::ViewAddress;
use crate::look;
use crate::pane::Pane;
use crate::warm;

/// Le survol tenu avant de précharger (un balayage de la barre ne demande rien).
const WARM_AFTER: Duration = Duration::from_millis(90);
/// Le corps d'un onglet de page.
const TAB: Pixels = px(25.0);
/// La hauteur de la barre, et le bas de la barre accrochée.
const BAR: f32 = 46.0;
const PINNED_BOTTOM: f32 = crate::stack::PINNED_TOP + 48.0;

impl Pane {
    /// L'adresse de la vue dans l'état où cette clé vaudrait `value`.
    fn address_with(&self, param: &str, value: &str) -> ViewAddress {
        let mut state = self.state();
        state.insert(param.to_owned(), value.to_owned());
        ViewAddress {
            state,
            ..self.address.clone()
        }
    }

    pub(super) fn warm_tab(&mut self, param: &str, value: &str, hovered: bool, cx: &mut Context<Self>) {
        if !hovered {
            self.ui.warm_timer = None;
            return;
        }
        let address = self.address_with(param, value);
        self.ui.warm_timer = Some(cx.spawn(async move |_, cx| {
            cx.background_executor().timer(WARM_AFTER).await;
            cx.update(|cx| warm::warm(address, cx));
        }));
    }

    pub(super) fn tabs_node(
        &mut self,
        key: &str,
        param: &str,
        style: ViewTabsStyle,
        selected: Option<&str>,
        tabs: &[ViewTab],
        cx: &mut Context<Self>,
    ) -> Div {
        // Un changement en attente SUR CETTE CLÉ : l'onglet voulu est déjà allumé.
        let current = match &self.wanted {
            Some(wanted) if self.touched.iter().any(|touched| touched == param) => wanted.get(param).cloned(),
            _ => selected.map(str::to_owned),
        };
        match style {
            // Dans une colonne, le segmenté garde SA largeur (une enveloppe en rangée : l'étirement s'arrête à elle).
            ViewTabsStyle::Segmented => {
                return div()
                    .flex()
                    .child(self.segmented_bar(key, param, tabs, current.as_deref(), cx));
            }
            ViewTabsStyle::Pills => return self.pills_bar(key, param, tabs, current.as_deref(), cx),
            ViewTabsStyle::Tabs => {}
        }
        let mut bar = div()
            .w_full()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x(px(26.0))
            .gap_y(px(6.0));
        for (index, tab) in tabs.iter().enumerate() {
            let on = current.as_deref() == Some(tab.value.as_str());
            bar = bar.child(self.page_tab(key, index, param, tab, on, cx));
        }
        bar
    }

    /// Un onglet de page : son nom en condensée, son compte à côté, un trait vif sous le courant.
    fn page_tab(
        &mut self,
        key: &str,
        index: usize,
        param: &str,
        tab: &ViewTab,
        on: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let p = theme::palette();
        let ink = if on { p.text_primary } else { p.text_tertiary };
        let glyph = tab
            .icon
            .as_deref()
            .and_then(look::glyph)
            .map(|glyph| icon(glyph, px(19.0), if on { p.accent } else { p.text_tertiary }));
        let badge = tab.badge.as_ref().map(|badge| {
            super::choice::tab_mark(badge).unwrap_or_else(|| {
                div()
                    .font_family(theme::FONT_TEXT)
                    .text_size(px(13.0))
                    .font_weight(WEIGHT_BOLD)
                    .text_color(if on { p.accent } else { p.text_tertiary })
                    .child(badge.label.clone())
            })
        });
        self.tab_item(key, index, param, tab, cx)
            .relative()
            .h(px(BAR))
            .flex()
            .items_center()
            .gap(px(8.0))
            .font_family(theme::title_family(TAB))
            .text_size(TAB)
            .font_weight(WEIGHT_BOLD)
            .text_color(ink)
            .when(!on, |item| item.hover(move |style| style.text_color(p.text_primary)))
            .children(glyph)
            .child(theme::title_text(tab.label.clone()))
            .children(badge)
            .when(on, |item| {
                item.child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .h(px(3.0))
                        .rounded(theme::RADIUS_PILL)
                        .bg(theme::cta_brand_gradient()),
                )
            })
    }

    /// Les gestes d'un onglet de page : changer la clé, quitter la recherche, remonter ; préparer sa vue au survol.
    fn tab_item(
        &mut self,
        key: &str,
        index: usize,
        param: &str,
        tab: &ViewTab,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let (click_param, click_value) = (param.to_owned(), tab.value.clone());
        let (hover_param, hover_value) = (param.to_owned(), tab.value.clone());
        div()
            .id(look::id(key, &format!("tab-{index}")))
            .flex_none()
            .cursor_pointer()
            .whitespace_nowrap()
            .children(bench::probe(format!("ext.tab.{}", tab.value)))
            .on_hover(cx.listener(move |pane, hovered: &bool, _, cx| {
                pane.warm_tab(&hover_param, &hover_value, *hovered, cx);
            }))
            .on_click(cx.listener(move |pane, _, _, cx| {
                let mut set = BTreeMap::from([(click_param.clone(), click_value.clone())]);
                // Changer d'onglet QUITTE la recherche de la page (H-28 : la requête se vide et l'onglet se
                // montre, au lieu des résultats d'avant).
                for key in pane.page_search_keys() {
                    set.insert(key, String::new());
                }
                pane.restate(set, cx);
                // Un autre onglet est une autre page : elle se lit depuis le haut.
                let _ = pane.stack.update(cx, |stack, cx| stack.to_top(cx));
            }))
    }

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
        let bottom = at.map(|at| if self.ui.sticky_pinned { PINNED_BOTTOM } else { at - scroll_top + BAR });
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

impl Pane {
    /// Les clés des RECHERCHES de la page (un champ de recherche d'un filtre immédiat, posé au premier
    /// niveau de la vue) qui portent une valeur : ce qu'un changement d'onglet principal remet à vide.
    pub(crate) fn page_search_keys(&self) -> Vec<String> {
        let state = self.state();
        let Some(doc) = self.doc.as_ref() else {
            return Vec::new();
        };
        doc.body
            .iter()
            .filter_map(|node| match node {
                ViewNode::Filters {
                    live: true, sections, ..
                } => Some(sections),
                _ => None,
            })
            .flat_map(|sections| sections.iter().flat_map(|section| section.fields.iter()))
            .filter(|field| field.kind == ViewFieldKind::Search)
            .filter(|field| state.get(&field.key).is_some_and(|value| !value.is_empty()))
            .map(|field| field.key.clone())
            .collect()
    }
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
