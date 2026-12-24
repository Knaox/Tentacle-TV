//! L'habit `settings` d'une section (contrat additif du 29/11) : les LIGNES GROUPÉES des Réglages,
//! comme l'administration des extensions dans CEF (`adminRows.tsx` : `Group`, `Row`). Le titre en
//! petites capitales, ses listes en UN panneau arrondi à séparateurs, la phrase SOUS le groupe ; une
//! ligne : tuile d'icône 36 (la marque à 16 %), intitulé 14, description 13, à droite l'état à point,
//! l'interrupteur ou le compteur qui s'enregistre seul, le chevron d'une ligne qui ouvre sa feuille.
//! Les autres enfants (un avis…) se dessinent comme d'habitude, sous le panneau.
use gpui::{AnyElement, Context, Div, FontWeight, Window, div, prelude::*, px};
use tentacle_client::{ViewBadge, ViewListItem, ViewNode};
use tentacle_gpui_kit::theme::{self, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, bench, icon};

use crate::fields::FieldLayout;
use crate::look;
use crate::pane::Pane;
use crate::pane::forms::FieldSink;

/// La pastille d'état à droite d'une ligne (`Chip dot`) : 24 de haut, le point de son ton.
pub(super) fn chip(badge: &ViewBadge) -> Div {
    let ink = look::tone(badge.tone);
    div()
        .h(px(24.0))
        .px(px(10.0))
        .flex()
        .items_center()
        .gap(px(6.0))
        .rounded(theme::RADIUS_PILL)
        .bg(ink.fill)
        .text_color(ink.ink)
        .text_size(px(12.0))
        .font_weight(WEIGHT_SEMIBOLD)
        .child(div().size(px(6.0)).flex_none().rounded(theme::RADIUS_PILL).bg(ink.ink))
        .child(div().whitespace_nowrap().child(badge.label.clone()))
}

impl Pane {
    /// L'habit `card` : une CARTE bordée (`ui-panel` de CEF, rayon 20, 20 de marge), titre 16, phrase,
    /// puis ses enfants — comme les blocs d'administration d'une extension dans CEF.
    pub(super) fn card_section(
        &mut self,
        key: &str,
        title: Option<&str>,
        subtitle: Option<&str>,
        children: &[ViewNode],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let p = theme::palette();
        let mut card = tentacle_gpui_kit::components::panel()
            .w_full()
            .p(px(20.0))
            .flex()
            .flex_col()
            .gap(px(16.0));
        let mut head = div().flex().flex_col().gap(px(4.0));
        if let Some(title) = title {
            head = head.child(
                div()
                    .text_size(px(16.0))
                    .line_height(px(24.0))
                    .font_weight(WEIGHT_SEMIBOLD)
                    .text_color(p.text_primary)
                    .child(title.to_owned()),
            );
        }
        if let Some(subtitle) = subtitle {
            head = head.child(
                div()
                    .text_size(px(14.0))
                    .line_height(px(20.0))
                    .text_color(p.text_tertiary)
                    .child(subtitle.to_owned()),
            );
        }
        if title.is_some() || subtitle.is_some() {
            card = card.child(head);
        }
        card.children(self.nodes(children, &format!("{key}.c"), 0, window, cx))
    }

    pub(super) fn settings_section(
        &mut self,
        key: &str,
        title: Option<&str>,
        caption: Option<&str>,
        children: &[ViewNode],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let p = theme::palette();
        let mut group = div().w_full().flex().flex_col();
        if let Some(title) = title {
            group = group.child(
                div()
                    .mb(px(8.0))
                    .px(px(4.0))
                    .text_size(px(12.0))
                    .line_height(px(16.0))
                    .font_weight(WEIGHT_SEMIBOLD)
                    .text_color(p.text_tertiary)
                    .child(title.to_uppercase()),
            );
        }
        let mut panel = div()
            .w_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .rounded(theme::RADIUS_2XL)
            .bg(p.fill_subtle)
            .border_1()
            .border_color(p.border_subtle);
        let mut rest: Vec<AnyElement> = Vec::new();
        let mut first = true;
        for (index, child) in children.iter().enumerate() {
            match child {
                ViewNode::List { items, .. } => {
                    for item in items {
                        let row = self.settings_row(&format!("{key}.{index}"), item, window, cx);
                        panel = panel.child(row.when(!first, |row| row.border_t_1().border_color(p.border_subtle)));
                        first = false;
                    }
                }
                other => rest.extend(self.nodes(std::slice::from_ref(other), &format!("{key}.{index}"), 0, window, cx)),
            }
        }
        group = group.child(panel);
        if let Some(caption) = caption {
            group = group.child(
                div()
                    .mt(px(8.0))
                    .px(px(4.0))
                    .text_size(px(13.0))
                    .line_height(px(21.0))
                    .text_color(p.text_tertiary)
                    .child(caption.to_owned()),
            );
        }
        group.children(rest.into_iter().map(|node| div().mt(px(12.0)).child(node)))
    }

    fn settings_row(
        &mut self,
        key: &str,
        item: &ViewListItem,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        let p = theme::palette();
        let scope = format!("{key}/{}", item.id);
        let mut tint = p.brand;
        tint.a = 0.16;
        let tile = div()
            .size(px(36.0))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(12.0))
            .bg(tint)
            .children(look::named_icon(item.icon.as_deref(), 18.0, p.brand_light));
        let mut words = div().min_w_0().flex_1().flex().flex_col().child(
            div()
                .text_size(px(14.0))
                .line_height(px(20.0))
                .font_weight(WEIGHT_MEDIUM)
                .text_color(p.text_primary)
                .child(item.title.clone()),
        );
        if let Some(subtitle) = &item.subtitle {
            words = words.child(
                div()
                    .mt(px(2.0))
                    .text_size(px(13.0))
                    .line_height(px(17.0))
                    .text_color(p.text_tertiary)
                    .child(subtitle.clone()),
            );
        }
        let mut tail = div().flex_none().flex().items_center().gap(px(8.0));
        tail = tail.children(item.badges.iter().map(chip));
        if !item.controls.is_empty() {
            let change = item
                .controls
                .iter()
                .find_map(|control| control.change.as_deref().cloned());
            let sink = change.map_or(FieldSink::None, |change| FieldSink::Control { change });
            tail = tail.child(self.field_set(&format!("ctl:{scope}"), &item.controls, FieldLayout::Inline, sink, cx));
        }
        let open = item.open.clone();
        if open.is_some() {
            tail = tail.child(icon(Icon::CaretRight, px(16.0), p.text_quaternary));
        }
        let _ = window;
        div()
            .id(look::id(&scope, "row"))
            .w_full()
            .min_h(px(60.0))
            .px(px(16.0))
            .py(px(10.0))
            .flex()
            .items_center()
            .gap(px(12.0))
            .font_weight(FontWeight::NORMAL)
            .children(bench::probe(format!("ext.item.{}", item.id)))
            .child(tile)
            .child(words)
            .child(tail)
            .when_some(open, |row, open| {
                row.cursor_pointer()
                    .hover(move |style| style.bg(theme::palette().fill_soft))
                    .on_click(cx.listener(move |pane, _, _, cx| pane.act(&open, &scope, Default::default(), None, cx)))
            })
    }
}
