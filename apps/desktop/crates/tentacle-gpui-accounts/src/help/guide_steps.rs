//! « Pour l'administrateur » du guide : le chapeau, puis une étape par panneau — son numéro à l'affiche, le
//! titre, « Facultatif », les paragraphes, l'exemple (à chasse fixe), les liens (un lien externe s'ouvre
//! dans le navigateur, un lien non permis à ce compte n'existe pas).
use gpui::{IntoElement, ParentElement, Pixels, SharedString, Styled, div, px};
use serde_json::Value;
use tentacle_gpui_kit::components::{Button, ButtonSize, Tone, panel, tag};
use tentacle_gpui_kit::{Icon, i18n, route, theme};

use super::{heading, prose};

fn tr(key: &str) -> String {
    i18n::tr(&format!("trailerHelp:{key}"))
}

fn link(step: &str, index: usize, link: &Value) -> Option<Button> {
    let target = link.get("target").filter(|target| !target.is_null())?;
    let href = target["href"].as_str()?.to_owned();
    let external = target["external"].as_bool() == Some(true);
    let label = link["labelKey"].as_str().map(tr).unwrap_or_default();
    let button = Button::new(SharedString::from(format!("guide-link-{step}-{index}")), label)
        .size(ButtonSize::Small)
        .on_click(move |_, _, cx| {
            if external {
                cx.open_url(&href);
            } else {
                route::navigate(href.clone(), cx);
            }
        });
    Some(if external {
        button.icon(Icon::ArrowSquareOut)
    } else {
        button
    })
}

fn step(step: &Value, number: usize) -> gpui::Div {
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
            .rounded(px(14.0))
            .bg(p.fill_subtle)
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
    let optional = (step["optional"].as_bool() == Some(true)).then(|| tag(tr("optional"), Tone::Neutral));
    let links = (!links.is_empty()).then(|| div().mt(px(14.0)).flex().flex_wrap().gap(px(8.0)).children(links));
    panel()
        .flex()
        .gap(px(20.0))
        .px(px(22.0))
        .py(px(20.0))
        .child(
            div()
                .w(px(26.0))
                .flex_none()
                .font_family(theme::FONT_TITLE)
                .font_weight(theme::WEIGHT_EXTRABOLD)
                .text_size(px(34.0))
                .line_height(px(30.0))
                .text_color(p.accent)
                .child(number.to_string()),
        )
        .child(
            div()
                .min_w_0()
                .flex_1()
                .child(
                    div()
                        .mb(px(6.0))
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(10.0))
                        .text_size(px(16.0))
                        .line_height(px(22.0))
                        .font_weight(theme::WEIGHT_650)
                        .text_color(p.text_primary)
                        .child(step["titleKey"].as_str().map(tr).unwrap_or_default())
                        .children(optional),
                )
                .children(first.map(prose))
                .children(example)
                .children(rest.iter().cloned().map(|text| prose(text).mt(px(8.0))))
                .children(links),
        )
}

/// La partie de l'administrateur.
pub fn admin(guide: &Value, width: Pixels) -> impl IntoElement {
    let steps = guide["steps"].as_array().cloned().unwrap_or_default();
    div()
        .child(heading(tr("partAdmin"), width))
        .child(prose(tr("adminLead")))
        .child(
            div()
                .mt(px(20.0))
                .flex()
                .flex_col()
                .gap(px(14.0))
                .children(steps.iter().enumerate().map(|(index, item)| step(item, index + 1))),
        )
}
