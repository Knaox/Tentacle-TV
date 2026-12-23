//! « Du neuf » › les versions passées : leur nom et ce qu'elles apportaient, en une ligne ; dépliées, une
//! nouveauté par ligne, qui se rouvre en grand au toucher.
use gpui::{AnyElement, Context, IntoElement, ParentElement, SharedString, Styled, div, prelude::*, px};
use tentacle_client::WhatsNewFeature;
use tentacle_gpui_kit::components::panel;
use tentacle_gpui_kit::{Icon, bench, icon, t, theme};

use super::page::{GAP, INNER, NewsPage, open};
use super::parts::{kind_badge, kind_dot};
use super::view::tr;

impl NewsPage {
    /// Une version passée : son nom, et dépliée, ses nouveautés.
    pub(super) fn past(
        &self,
        version: &'static str,
        features: &[WhatsNewFeature],
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = theme::palette();
        let is_open = self.open.contains(version);
        let names: Vec<String> = features.iter().map(|feature| tr(&feature.title_key)).collect();
        let head = div()
            .id(SharedString::from(format!("news-version-{version}")))
            .relative()
            .children(bench::probe(format!("news.version.{version}")))
            .tab_index(0)
            .flex()
            .items_center()
            .gap(px(14.0))
            .cursor_pointer()
            .child(icon(
                if is_open { Icon::CaretDown } else { Icon::CaretRight },
                px(15.0),
                p.text_tertiary,
            ))
            .child(
                div()
                    .flex_none()
                    .text_size(px(16.0))
                    .line_height(px(22.0))
                    .font_weight(theme::WEIGHT_650)
                    .text_color(p.text_primary)
                    .child(t!("mueSettings:news.version", version = version)),
            )
            .children((!is_open).then(|| {
                div()
                    .min_w_0()
                    .flex_1()
                    .truncate()
                    .text_size(px(14.0))
                    .text_color(p.text_tertiary)
                    .child(names.join(" · "))
            }))
            .on_click(cx.listener(move |view, _, _, cx| {
                if !view.open.remove(version) {
                    view.open.insert(version);
                }
                cx.notify();
            }));
        let rows = is_open.then(|| {
            div()
                .mt(px(8.0))
                .children(features.iter().enumerate().map(|(index, feature)| {
                    let all = features.to_vec();
                    div()
                        .id(SharedString::from(format!("news-past-{version}-{index}")))
                        .tab_index(0)
                        .py(px(14.0))
                        .flex()
                        .items_start()
                        .gap(px(14.0))
                        .border_t_1()
                        .border_color(p.border_subtle)
                        .cursor_pointer()
                        .child(kind_dot(feature.kind))
                        .child(
                            div()
                                .min_w_0()
                                .flex_1()
                                .child(
                                    div()
                                        .text_size(px(15.0))
                                        .line_height(px(22.0))
                                        .font_weight(theme::WEIGHT_SEMIBOLD)
                                        .text_color(p.text_primary)
                                        .child(tr(&feature.title_key)),
                                )
                                .child(
                                    div()
                                        .text_size(px(14.0))
                                        .line_height(px(20.0))
                                        .text_color(p.text_tertiary)
                                        .child(tr(&feature.body_key)),
                                ),
                        )
                        .child(kind_badge(feature.kind))
                        .on_click(move |_, _, cx| open(version, all.clone(), index, cx))
                }))
        });
        panel()
            .mt(px(GAP))
            .px(px(INNER))
            .py(px(18.0))
            .child(head)
            .children(rows)
            .into_any_element()
    }
}
