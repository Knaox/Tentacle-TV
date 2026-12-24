//! Les ONGLETS : une clé de l'état de la vue. Cliquer en change la valeur et relit ; l'onglet
//! cliqué s'allume DANS L'IMAGE du clic (avant la réponse), sa vue vient du cache si elle y est.
//! Survoler un onglet un instant PRÉCHARGE sa vue : le clic qui suit n'attend rien.
//!
//! Trois habits : `tabs` — les grands onglets d'une page, dans la police des titres ; accrochés au défilement, ils se
//! serrent en un segmenté sur leur plaque — ; `segmented` et `pills` — `choice.rs`.
use std::collections::BTreeMap;
use std::time::Duration;

use gpui::{Context, Div, Pixels, Stateful, div, prelude::*, px};
use tentacle_client::{ViewFieldKind, ViewNode, ViewTab, ViewTabsStyle};
use tentacle_gpui_kit::theme::{self, WEIGHT_BOLD};
use tentacle_gpui_kit::{bench, icon};

use crate::ask::ViewAddress;
use crate::look;
use crate::pane::Pane;
use crate::warm;

/// Le survol tenu avant de précharger (un balayage de la barre ne demande rien).
const WARM_AFTER: Duration = Duration::from_millis(90);
/// Le corps d'un onglet de page.
const TAB: Pixels = px(25.0);
/// La hauteur de la barre.
pub(super) const BAR: f32 = 46.0;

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
        // Sur une scène, un onglet éteint reste lisible par-dessus l'image.
        let quiet = if self.ui.scene_height > px(0.0) {
            theme::hex_alpha(0xFFFFFF, 0.82)
        } else {
            p.text_tertiary
        };
        let ink = if on { p.text_primary } else { quiet };
        let glyph = tab
            .icon
            .as_deref()
            .and_then(look::glyph)
            .map(|glyph| icon(glyph, px(19.0), if on { p.accent } else { quiet }));
        let badge = tab.badge.as_ref().map(|badge| {
            super::choice::tab_mark(badge).unwrap_or_else(|| {
                div()
                    .font_family(theme::FONT_TEXT)
                    .text_size(px(13.0))
                    .font_weight(WEIGHT_BOLD)
                    .text_color(if on { p.accent } else { quiet })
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
    pub(super) fn tab_item(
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
