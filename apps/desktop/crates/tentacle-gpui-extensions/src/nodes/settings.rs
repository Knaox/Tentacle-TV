//! Les habits `settings` et `card` d'une section (contrat additif du 29/11) : les PANNEAUX de réglages de l'app. Un
//! titre et sa phrase, puis ses lignes, un filet entre deux ; une ligne : sa tuile d'icône, son intitulé et sa phrase, à
//! droite son état, l'interrupteur ou le compteur qui s'enregistre seul, le chevron d'une ligne qui ouvre sa feuille.
use gpui::{AnyElement, Context, Div, Window, div, prelude::*, px};
use tentacle_client::{ViewBadge, ViewListItem, ViewNode, ViewTone};
use tentacle_gpui_kit::components::{Tone, panel, tag};
use tentacle_gpui_kit::theme::{self, WEIGHT_650, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, bench, icon};

use crate::fields::FieldLayout;
use crate::look;
use crate::pane::Pane;
use crate::pane::forms::FieldSink;

/// Un état, dans l'étiquette des réglages de l'app.
pub(super) fn chip(badge: &ViewBadge) -> Div {
    let tone = match badge.tone {
        ViewTone::Success => Tone::Success,
        ViewTone::Warning => Tone::Warning,
        ViewTone::Danger => Tone::Danger,
        ViewTone::Info => Tone::Info,
        ViewTone::Brand => Tone::Key,
        ViewTone::Neutral => Tone::Neutral,
    };
    tag(badge.label.clone(), tone).flex_none()
}

/// Un panneau de réglages (`pan` de la maquette) : sans bord, sa marge, son titre, sa phrase.
fn titled_panel(title: Option<&str>, phrase: Option<&str>) -> Div {
    let p = theme::palette();
    let heading = title.map(|title| {
        div()
            .text_size(px(16.0))
            .line_height(px(22.0))
            .font_weight(WEIGHT_650)
            .text_color(p.text_primary)
            .child(title.to_owned())
    });
    panel()
        .w_full()
        .px(px(22.0))
        .py(px(20.0))
        .flex()
        .flex_col()
        .children(heading)
        .children(phrase.map(|phrase| hint(phrase).mt(px(4.0)).max_w(px(640.0))))
}

fn hint(text: &str) -> Div {
    div()
        .text_size(px(14.0))
        .line_height(px(20.0))
        .text_color(theme::palette().text_tertiary)
        .child(text.to_owned())
}

impl Pane {
    /// L'habit `card` : un panneau, son titre et sa phrase, puis ses enfants.
    pub(super) fn card_section(
        &mut self,
        key: &str,
        title: Option<&str>,
        subtitle: Option<&str>,
        children: &[ViewNode],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let body = self.nodes(children, &format!("{key}.c"), 0, window, cx);
        let named = title.is_some() || subtitle.is_some();
        titled_panel(title, subtitle).child(
            div()
                .w_full()
                .when(named, |body| body.mt(px(16.0)))
                .flex()
                .flex_col()
                .gap(px(16.0))
                .children(body),
        )
    }

    /// L'habit `settings` : un panneau de lignes ; `caption` dit à quoi il sert, sous son titre. Ce qui n'est pas une
    /// ligne suit le panneau.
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
        let mut lines = div().w_full().flex().flex_col();
        let mut rest: Vec<AnyElement> = Vec::new();
        let mut first = true;
        for (index, child) in children.iter().enumerate() {
            match child {
                ViewNode::List { items, .. } => {
                    for item in items {
                        let row = self.settings_row(&format!("{key}.{index}"), item, cx);
                        let line = div().when(!first, |line| line.border_t_1().border_color(p.border_subtle));
                        lines = lines.child(line.child(row));
                        first = false;
                    }
                }
                other => rest.extend(self.nodes(std::slice::from_ref(other), &format!("{key}.{index}"), 0, window, cx)),
            }
        }
        let panel = titled_panel(title, caption).pb(px(8.0)).child(lines.mt(px(6.0)));
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .when(!first, |group| group.child(panel))
            .children(rest)
    }

    fn settings_row(&mut self, key: &str, item: &ViewListItem, cx: &mut Context<Self>) -> gpui::Stateful<Div> {
        let p = theme::palette();
        let scope = format!("{key}/{}", item.id);
        let tile = item.icon.as_deref().map(|glyph| {
            div()
                .size(px(38.0))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(12.0))
                .bg(p.accent_soft)
                .children(look::named_icon(Some(glyph), 19.0, p.accent))
        });
        let words = div()
            .min_w_0()
            .flex_1()
            .child(
                div()
                    .text_size(px(15.0))
                    .line_height(px(22.0))
                    .font_weight(WEIGHT_SEMIBOLD)
                    .text_color(p.text_primary)
                    .child(item.title.clone()),
            )
            .children(item.subtitle.as_deref().map(hint));
        let mut tail = div().flex_none().flex().items_center().gap(px(10.0));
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
            tail = tail.child(icon(Icon::CaretRight, px(16.0), p.text_tertiary));
        }
        div()
            .id(look::id(&scope, "row"))
            // La ligne qui s'ouvre s'éclaire d'un bord à l'autre du panneau, à peine plus large que ses mots.
            .mx(px(-10.0))
            .px(px(10.0))
            .my(px(4.0))
            .py(px(10.0))
            .rounded(px(12.0))
            .flex()
            .items_center()
            .gap(px(16.0))
            .children(bench::probe(format!("ext.item.{}", item.id)))
            .children(tile)
            .child(words)
            .child(tail)
            .when_some(open, |row, open| {
                row.cursor_pointer()
                    .hover(move |style| style.bg(p.fill_faint))
                    .on_click(cx.listener(move |pane, _, _, cx| pane.act(&open, &scope, Default::default(), None, cx)))
            })
    }
}
