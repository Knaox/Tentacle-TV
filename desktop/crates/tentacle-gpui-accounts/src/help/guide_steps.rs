//! « Pour l'administrateur » du guide (`GuideAdmin.tsx`, `GuideStep.tsx`, `GuideLinks.tsx`) : le
//! chapeau, puis une étape par panneau — le numéro dans un rond de 32 (`--surface-3`), le titre,
//! « Facultatif », les paragraphes, l'exemple (bloc à chasse fixe), les liens (pilules ; un lien
//! externe s'ouvre dans le navigateur, un lien de l'app y navigue, un lien non permis n'existe pas).
use gpui::{IntoElement, ParentElement, SharedString, Styled, Window, div, prelude::*, px};
use serde_json::Value;
use tentacle_gpui_kit::components::panel;
use tentacle_gpui_kit::{i18n, route, theme};

use crate::text::tracked_line;

fn tr(key: &str) -> String {
    i18n::tr(&format!("trailerHelp:{key}"))
}

fn paragraph(text: String) -> gpui::Div {
    div()
        .mt(px(8.0))
        .text_size(px(15.0))
        .line_height(px(24.375))
        .text_color(theme::palette().text_secondary)
        .child(text)
}

fn link(step: &str, index: usize, link: &Value) -> Option<gpui::Stateful<gpui::Div>> {
    let p = theme::palette();
    let target = link.get("target").filter(|target| !target.is_null())?;
    let href = target["href"].as_str()?.to_owned();
    let external = target["external"].as_bool() == Some(true);
    let label = link["labelKey"].as_str().map(tr).unwrap_or_default();
    Some(
        div()
            .id(SharedString::from(format!("guide-link-{step}-{index}")))
            .h(px(32.0))
            .px(px(14.0))
            .flex()
            .items_center()
            .rounded(theme::RADIUS_PILL)
            .bg(p.fill_soft)
            .text_size(px(13.0))
            .font_weight(theme::WEIGHT_SEMIBOLD)
            .text_color(p.text_primary)
            .cursor_pointer()
            .hover(move |style| style.bg(p.fill_strong))
            .child(label)
            .on_click(move |_, _, cx| {
                if external {
                    cx.open_url(&href);
                } else {
                    route::navigate(href.clone(), cx);
                }
            }),
    )
}

fn step(step: &Value, number: usize, window: &mut Window) -> gpui::Div {
    let p = theme::palette();
    let id = step["id"].as_str().unwrap_or_default().to_owned();
    let paragraphs: Vec<String> = step["paragraphKeys"]
        .as_array()
        .map(|keys| keys.iter().filter_map(Value::as_str).map(tr).collect())
        .unwrap_or_default();
    let (first, rest) = paragraphs
        .split_first()
        .map_or((None, &[][..]), |(first, rest)| (Some(first.clone()), rest));
    let example = step["exampleKey"].as_str().map(|key| {
        div()
            .mt(px(12.0))
            .rounded(theme::RADIUS_XL)
            .bg(p.surface_2)
            .px(px(16.0))
            .py(px(12.0))
            .font_family(tentacle_gpui_kit::theme::FONT_MONO)
            .text_size(px(13.0))
            .line_height(px(24.0))
            .text_color(p.text_secondary)
            .child(tr(key))
    });
    let links: Vec<_> = step["links"]
        .as_array()
        .map(|links| {
            links
                .iter()
                .enumerate()
                .filter_map(|(index, item)| link(&id, index, item))
                .collect()
        })
        .unwrap_or_default();
    let optional = step["optional"].as_bool() == Some(true);
    panel()
        .flex()
        .gap(px(16.0))
        .p(px(20.0))
        .child(
            div()
                .size(px(32.0))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_PILL)
                .bg(p.surface_3)
                .text_size(px(14.0))
                .font_weight(theme::WEIGHT_SEMIBOLD)
                .text_color(p.text_primary)
                .child(number.to_string()),
        )
        .child(
            div()
                .min_w_0()
                .flex_1()
                .child(
                    div()
                        .pt(px(2.0))
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_x(px(8.0))
                        .child(tracked_line(
                            step["titleKey"].as_str().map(tr).unwrap_or_default(),
                            theme::HEADING_3,
                            p.text_primary,
                            window,
                        ))
                        .children(optional.then(|| {
                            div()
                                .h(px(22.0))
                                .px(px(8.0))
                                .flex()
                                .items_center()
                                .rounded(theme::RADIUS_PILL)
                                .bg(p.fill_soft)
                                .text_size(px(12.0))
                                .font_weight(theme::WEIGHT_MEDIUM)
                                .text_color(p.text_secondary)
                                .child(tr("optional"))
                        })),
                )
                .children(first.map(paragraph))
                .children(example)
                .children(rest.iter().cloned().map(paragraph))
                .children(
                    (!links.is_empty()).then(|| div().mt(px(16.0)).flex().flex_wrap().gap(px(8.0)).children(links)),
                ),
        )
}

/// La partie de l'administrateur.
pub fn admin(guide: &Value, window: &mut Window) -> impl IntoElement {
    let p = theme::palette();
    let steps = guide["steps"].as_array().cloned().unwrap_or_default();
    let mut list = div().mt(px(20.0)).flex().flex_col().gap(px(12.0));
    for (index, item) in steps.iter().enumerate() {
        list = list.child(step(item, index + 1, window));
    }
    div()
        .child(tracked_line(tr("partAdmin"), theme::HEADING_1, p.text_primary, window))
        .child(paragraph(tr("adminLead")).max_w(px(609.0)))
        .child(list)
}
