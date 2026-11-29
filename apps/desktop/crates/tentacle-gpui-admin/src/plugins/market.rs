//! L'onglet « Marketplace » (`MarketplaceTab`, `MarketplaceCard`, `CatalogEntryAction`) : une carte
//! par plugin publié — tuile, nom, auteur et version, pastilles (officiel ou source, installé
//! ou mise à jour, catégorie), description, mots-clés ; « Installer », sinon son état.
use gpui::{
    Context, Div, FontWeight, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder, px,
};
use serde_json::Value;
use tentacle_gpui_kit::components::{Button, ButtonVariant, tip};
use tentacle_gpui_kit::{Icon, t, theme};

use super::installed::grid;
use super::sources::plain_pill;
use super::{PluginsData, PluginsPage, flag, text};
use crate::kit::{self, Tone};

const VISIBLE_TAGS: usize = 3;

impl PluginsPage {
    pub(super) fn market_tab(&self, data: &PluginsData, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        if data.market.is_empty() {
            let active = data.sources.iter().any(|source| flag(source, "enabled"));
            let (title, hint) = if active {
                (
                    "adminPlugins:noMarketplacePlugins",
                    "adminPlugins:noMarketplacePluginsHint",
                )
            } else {
                ("adminPlugins:noActiveSource", "adminPlugins:noActiveSourceHint")
            };
            return div()
                .py(px(64.0))
                .flex()
                .flex_col()
                .items_center()
                .text_center()
                .child(
                    div()
                        .text_size(px(20.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.text_primary)
                        .child(t!(title)),
                )
                .child(
                    div()
                        .mt(px(8.0))
                        .text_size(px(14.0))
                        .text_color(p.text_tertiary)
                        .child(t!(hint)),
                );
        }
        let query = self.market_query.read(cx).value().to_string();
        let shown = super::catalog::shown(&data.market, self.category.as_deref(), &query);
        let toolbar = self.market_toolbar(data, shown.len(), cx);
        if shown.is_empty() {
            let said = if query.trim().is_empty() {
                t!("adminPlugins:noResults")
            } else {
                t!("adminPlugins:noResultsFor", query = query.trim().to_owned())
            };
            return div().child(toolbar).child(
                div()
                    .py(px(48.0))
                    .text_center()
                    .text_size(px(14.0))
                    .text_color(p.text_tertiary)
                    .child(said),
            );
        }
        let cards = shown
            .into_iter()
            .map(|index| self.market_card(index, &data.market[index], cx).into_any_element())
            .collect();
        div().child(toolbar).child(grid(cards, 3))
    }

    fn market_card(&self, index: usize, entry: &Value, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let author = text(entry, "author");
        let byline = if author.is_empty() {
            text(entry, "pluginId").to_owned()
        } else {
            t!("adminPlugins:byAuthor", author = author.to_owned())
        };
        let installed = flag(entry, "installed");
        let update = flag(entry, "updateAvailable");
        let mut pills = div().mt(px(12.0)).flex().flex_wrap().gap(px(6.0));
        pills = pills.child(if flag(entry, "official") {
            super::card_parts::shield_pill(Tone::Brand, t!("adminPlugins:official"))
        } else {
            plain_pill(Tone::Neutral, text(entry, "sourceName").to_owned())
        });
        if installed {
            pills = pills.child(if update {
                kit::pill(
                    Tone::Brand,
                    t!(
                        "adminPlugins:updateAvailable",
                        version = text(entry, "version").to_owned()
                    ),
                    true,
                )
            } else {
                kit::pill(Tone::Success, t!("adminPlugins:installed"), true)
            });
        }
        let category = text(entry, "category");
        if !category.is_empty() {
            pills = pills.child(plain_pill(Tone::Neutral, super::catalog::category_label(category)));
        }
        let description = text(entry, "description");
        let tags: Vec<String> = entry
            .get("tags")
            .and_then(Value::as_array)
            .map(|tags| {
                tags.iter()
                    .filter_map(Value::as_str)
                    .map(|tag| format!("#{tag}"))
                    .collect()
            })
            .unwrap_or_default();
        let tag_line = (!tags.is_empty()).then(|| {
            let mut line = tags.iter().take(VISIBLE_TAGS).cloned().collect::<Vec<_>>().join("  ");
            if tags.len() > VISIBLE_TAGS {
                line.push_str(&format!("  +{}", tags.len() - VISIBLE_TAGS));
            }
            line
        });
        let action = if flag(entry, "incompatible") {
            kit::pill(
                Tone::Warning,
                t!(
                    "adminPlugins:requiresServer",
                    version = text(entry, "minAppVersion").to_owned()
                ),
                false,
            )
            .into_any_element()
        } else if installed && !update {
            kit::pill(
                Tone::Success,
                t!(
                    "adminPlugins:installedVersion",
                    version = text(entry, "installedVersion").to_owned()
                ),
                false,
            )
            .into_any_element()
        } else if installed {
            div().into_any_element()
        } else {
            let target = entry.clone();
            let installing = self.busy.as_deref() == Some(&format!("install:{}", text(entry, "pluginId")));
            Button::new(
                ("plugin-install", index),
                t!(if installing {
                    "adminPlugins:installing"
                } else {
                    "adminPlugins:install"
                }),
            )
            .variant(ButtonVariant::Accent)
            .icon(Icon::DownloadSimple)
            .disabled(self.busy.is_some())
            .on_click(cx.listener(move |page, _, _, cx| page.install(&target, cx)))
            .into_any_element()
        };
        let opened = entry.clone();
        let details = Button::new(("plugin-details", index), t!("adminPlugins:details"))
            .icon(Icon::Info)
            .variant(ButtonVariant::Soft)
            .on_click(cx.listener(move |page, _, _, cx| page.open_details(&opened, cx)));
        kit_card()
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(16.0))
                    .child(super::card_parts::tile(
                        &self.installed_twin(entry),
                        &super::market_name(entry),
                        false,
                        false,
                    ))
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .child(
                                // `title={entry.name}` de CEF.
                                div()
                                    .id(("market-name", index))
                                    .truncate()
                                    .text_size(px(16.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(p.text_primary)
                                    .tooltip(tip(super::market_name(entry)))
                                    .child(super::market_name(entry)),
                            )
                            .child(
                                div()
                                    .mt(px(2.0))
                                    .truncate()
                                    .text_size(px(12.0))
                                    .text_color(p.text_tertiary)
                                    .child(format!("{byline} · v{}", text(entry, "version"))),
                            ),
                    ),
            )
            .child(pills)
            .child(
                div()
                    .mt(px(12.0))
                    .flex_1()
                    .text_size(px(14.0))
                    .line_height(px(22.75))
                    .text_color(p.text_tertiary)
                    .line_clamp(3)
                    .text_ellipsis()
                    .child(if description.is_empty() {
                        t!("adminPlugins:noDescription")
                    } else {
                        description.to_owned()
                    }),
            )
            .when_some(tag_line, |card, line| {
                card.child(
                    div()
                        .mt(px(8.0))
                        .truncate()
                        .text_size(px(12.0))
                        .text_color(p.text_quaternary)
                        .child(line),
                )
            })
            .child(
                div()
                    .mt(px(16.0))
                    .pt(px(16.0))
                    .border_t_1()
                    .border_color(p.border_subtle)
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(action)
                    .child(div().ml_auto().child(details)),
            )
    }
}

/// `ui-panel flex flex-col p-5`.
fn kit_card() -> Div {
    tentacle_gpui_kit::components::panel().p(px(20.0)).flex().flex_col()
}
