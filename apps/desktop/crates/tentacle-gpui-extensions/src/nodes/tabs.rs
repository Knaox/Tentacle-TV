//! Les ONGLETS : une clé de l'état de la vue. Cliquer en change la valeur et relit ; l'onglet
//! cliqué s'allume DANS L'IMAGE du clic (avant la réponse), sa vue vient du cache si elle y est.
//! Survoler un onglet un instant PRÉCHARGE sa vue : le clic qui suit n'attend rien.
//!
//! Trois habits : `tabs` — la barre d'une page (le hub) ; `segmented` et `pills` — `choice.rs`.
use std::collections::BTreeMap;
use std::time::Duration;

use gpui::{Context, Div, canvas, div, prelude::*, px};
use tentacle_client::{ViewFieldKind, ViewNode, ViewTab, ViewTabsStyle};
use tentacle_gpui_kit::theme::{self, WEIGHT_BOLD, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{bench, icon};

use crate::ask::ViewAddress;
use crate::look;
use crate::pane::Pane;
use crate::warm;

/// Le survol tenu avant de précharger (un balayage de la barre ne demande rien).
const WARM_AFTER: Duration = Duration::from_millis(90);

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
        let p = theme::palette();
        // Les onglets d'une page : ceux de la refonte, une piste et l'onglet courant à l'encre inversée.
        let mut bar = div()
            .max_w_full()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(2.0))
            .p(px(3.0))
            .rounded(px(24.0))
            .bg(p.fill_subtle);
        for (index, tab) in tabs.iter().enumerate() {
            let on = current.as_deref() == Some(tab.value.as_str());
            let (click_param, click_value) = (param.to_owned(), tab.value.clone());
            let (hover_param, hover_value) = (param.to_owned(), tab.value.clone());
            let glyph = tab
                .icon
                .as_deref()
                .and_then(look::glyph)
                .map(|glyph| icon(glyph, px(17.0), if on { p.cta_primary_fg } else { p.text_secondary }));
            let badge = tab.badge.as_ref().map(|badge| {
                if let Some(dot) = super::choice::tab_mark(badge) {
                    return dot;
                }
                div()
                    .h(px(20.0))
                    .min_w(px(20.0))
                    .px(px(6.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(theme::RADIUS_PILL)
                    .bg(p.accent_soft)
                    .text_color(if on { p.cta_primary_fg } else { p.accent })
                    .text_size(px(11.0))
                    .font_weight(WEIGHT_BOLD)
                    .child(badge.label.clone())
            });
            let mut item = div()
                .id(look::id(key, &format!("tab-{index}")))
                .relative()
                .min_h(px(40.0))
                .px(px(16.0))
                .rounded(theme::RADIUS_PILL)
                .flex()
                .items_center()
                .gap(px(8.0))
                .text_size(px(14.0))
                .font_weight(WEIGHT_SEMIBOLD)
                .cursor_pointer()
                .children(bench::probe(format!("ext.tab.{}", tab.value)))
                .children(glyph)
                .child(tab.label.clone())
                .children(badge)
                .on_hover(cx.listener(move |pane, hovered: &bool, _, cx| {
                    pane.warm_tab(&hover_param, &hover_value, *hovered, cx);
                }))
                .on_click(cx.listener(move |pane, _, _, cx| {
                    let mut set = BTreeMap::from([(click_param.clone(), click_value.clone())]);
                    // Changer d'onglet QUITTE la recherche de la page (H-28, `goTo` de la référence : la
                    // requête se vide et l'onglet se montre, au lieu des résultats d'avant).
                    for key in pane.page_search_keys() {
                        set.insert(key, String::new());
                    }
                    pane.restate(set, cx);
                }));
            item = if on {
                item.bg(p.cta_primary_bg).text_color(p.cta_primary_fg)
            } else {
                item.text_color(p.text_secondary)
                    .hover(move |style| style.bg(p.fill_subtle).text_color(p.text_primary))
            };
            bar = bar.child(item);
        }
        // En rangée : la piste garde la largeur de ses onglets.
        div().w_full().flex().child(bar)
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
        self.ui.sticky_pinned = sticky_pinned(scroll_top, self.ui.sticky_offset.get());
        if !self.ui.sticky_pinned {
            return None;
        }
        let (key, node) = self.ui.sticky.clone()?;
        let ViewNode::Tabs {
            param,
            style,
            selected,
            tabs,
            ..
        } = &node
        else {
            return None;
        };
        Some(self.tabs_node(&key, param, *style, selected.as_deref(), tabs, cx))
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
