//! L'onglet « Installés » (`InstalledTab`, `InstalledPluginCard`) : l'état vide qui mène au
//! catalogue, sinon une carte par plugin — tuile, nom, identifiant et version, l'interrupteur,
//! l'état, la mise à jour proposée, la source ; « Mettre à jour », « Désinstaller ».
use gpui::{
    AnyElement, Context, Div, FontWeight, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, div, prelude::FluentBuilder, px,
};
use serde_json::Value;
use tentacle_gpui_kit::components::{Button, ButtonVariant, panel, tip};
use tentacle_gpui_kit::{Icon, icon, route, t, theme};

use super::{PluginsData, PluginsPage, flag, text};
use crate::kit::{self, Tone};
use crate::switch::switch;

/// Les initiales d'un nom (deux mots au plus), le repli de la tuile d'une extension.
pub(super) fn initials(name: &str) -> String {
    name.split_whitespace()
        .filter_map(|word| word.chars().next())
        .take(2)
        .collect::<String>()
        .to_uppercase()
}

/// La grille des cartes (`auto-fill, minmax(…, 1fr)`) : `columns` par rangée — les installés
/// (28rem) en ont deux à 1 440, le marketplace (20rem) trois.
pub(super) fn grid(cards: Vec<AnyElement>, columns: usize) -> Div {
    let mut grid = div().flex().flex_col().gap(px(16.0));
    let mut cards = cards.into_iter().peekable();
    while cards.peek().is_some() {
        let mut row = div().flex().gap(px(16.0));
        for _ in 0..columns {
            row = row.child(div().flex_1().min_w_0().children(cards.next()));
        }
        grid = grid.child(row);
    }
    grid
}

impl PluginsPage {
    pub(super) fn installed_tab(&self, data: &PluginsData, cx: &mut Context<Self>) -> Div {
        if data.installed.is_empty() {
            return self.empty(cx);
        }
        let cards = data
            .installed
            .iter()
            .enumerate()
            .map(|(index, plugin)| self.installed_card(index, plugin, data, cx).into_any_element())
            .collect();
        grid(cards, 2)
    }

    /// `EmptyState` : le rond de marque (64), le titre, la phrase, « Explorer le catalogue ».
    fn empty(&self, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let mut edge = p.brand;
        edge.a = 0.25;
        div().flex().justify_center().child(
            div()
                .max_w(px(448.0))
                .px(px(24.0))
                .py(px(64.0))
                .flex()
                .flex_col()
                .items_center()
                .text_center()
                .child(
                    div()
                        .mb(px(20.0))
                        .size(px(64.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(theme::RADIUS_PILL)
                        .bg(p.brand_soft)
                        .border_1()
                        .border_color(edge)
                        .child(icon(Icon::PuzzlePiece, px(28.0), p.brand_light)),
                )
                .child(
                    div()
                        .text_size(px(20.0))
                        .line_height(px(28.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.text_primary)
                        .child(t!("adminPlugins:noPlugins")),
                )
                .child(
                    div()
                        .mt(px(8.0))
                        .text_size(px(14.0))
                        .line_height(px(22.75))
                        .text_color(p.text_tertiary)
                        .child(t!("adminPlugins:noPluginsHint")),
                )
                .child(
                    div().mt(px(24.0)).child(
                        div()
                            .id("plugins-browse")
                            .h(px(40.0))
                            .px(px(18.0))
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .rounded(theme::RADIUS_PILL)
                            .bg(p.accent_soft)
                            .text_size(px(14.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.accent)
                            .cursor_pointer()
                            .child(icon(Icon::Storefront, px(16.0), p.accent))
                            .child(t!("adminPlugins:browseCatalog"))
                            .on_click(cx.listener(|page, _, _, cx| {
                                page.tab = "marketplace";
                                cx.notify();
                            })),
                    ),
                ),
        )
    }

    fn installed_card(&self, index: usize, plugin: &Value, data: &PluginsData, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let plugin_id = text(plugin, "pluginId").to_owned();
        let enabled = flag(plugin, "enabled");
        let entry = data.market.iter().find(|entry| text(entry, "pluginId") == plugin_id);
        let update = entry
            .filter(|entry| flag(entry, "updateAvailable"))
            .map(|entry| text(entry, "version").to_owned());
        let source = data
            .sources
            .iter()
            .find(|source| text(source, "id") == text(plugin, "sourceId"));
        let toggle_key = format!("toggle:{plugin_id}");
        let busy = self.busy.is_some();
        let locked = busy && self.busy.as_deref() != Some(&format!("uninstall:{plugin_id}"));
        let target = plugin.clone();
        let mut pills = div()
            .mt(px(12.0))
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(6.0))
            .child(kit::pill(
                if enabled { Tone::Success } else { Tone::Neutral },
                t!(if enabled {
                    "adminPlugins:stateEnabled"
                } else {
                    "adminPlugins:stateDisabled"
                }),
                true,
            ));
        if let Some(version) = &update {
            pills = pills.child(kit::pill(
                Tone::Brand,
                t!("adminPlugins:updateAvailable", version = version.clone()),
                true,
            ));
        }
        pills = pills.children(super::card_parts::server_module_pill(plugin));
        pills = pills.children(source.map(super::card_parts::source_pill));
        let configure = super::catalog::config_route(plugin).filter(|path| route::knows(path, cx));
        let update_target = plugin.clone();
        let uninstall_target = plugin.clone();
        panel()
            .p(px(20.0))
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(16.0))
                    .child(super::card_parts::tile(
                        plugin,
                        &super::installed_name(plugin, &data.market),
                        !enabled,
                        false,
                    ))
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .child(
                                div()
                                    .flex()
                                    .items_start()
                                    .justify_between()
                                    .gap(px(12.0))
                                    .child(
                                        div()
                                            .min_w_0()
                                            .child(
                                                // `title={plugin.name}` de CEF : le nom coupé se lit entier.
                                                div()
                                                    .id(("plugin-name", index))
                                                    .truncate()
                                                    .text_size(px(16.0))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(p.text_primary)
                                                    .tooltip(tip(super::installed_name(plugin, &data.market)))
                                                    .child(super::installed_name(plugin, &data.market)),
                                            )
                                            .child(super::card_parts::identity(plugin)),
                                    )
                                    .child(switch(
                                        ("plugin-toggle", index),
                                        enabled,
                                        busy,
                                        self.moved.contains(&toggle_key),
                                        cx.listener(move |page, _, _, cx| page.toggle(&target, cx)),
                                    )),
                            )
                            .child(pills),
                    ),
            )
            .children(
                entry
                    .map(|entry| text(entry, "description"))
                    .filter(|text| !text.is_empty())
                    .map(|description| {
                        div()
                            .mt(px(12.0))
                            .text_size(px(14.0))
                            .line_height(px(22.75))
                            .text_color(p.text_tertiary)
                            .line_clamp(2)
                            .text_ellipsis()
                            .child(description.to_owned())
                    }),
            )
            .children(self.tool_grants(index, plugin, cx))
            .child(
                div()
                    .mt(px(16.0))
                    .pt(px(16.0))
                    .border_t_1()
                    .border_color(p.border_subtle)
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .when_some(configure, |row, path| {
                        row.child(
                            Button::new(("plugin-configure", index), t!("adminPlugins:configure"))
                                .variant(ButtonVariant::Soft)
                                .icon(Icon::SlidersHorizontal)
                                .on_click(move |_, _, cx| route::navigate(path.as_str(), cx)),
                        )
                    })
                    .when(update.is_some(), |row| {
                        row.child(
                            Button::new(("plugin-update", index), t!("adminPlugins:update"))
                                .variant(ButtonVariant::Accent)
                                .disabled(busy)
                                .on_click(cx.listener(move |page, _, _, cx| page.update(&update_target, cx))),
                        )
                    })
                    .child(
                        // Verrouillé pendant un AUTRE geste : la bulle de CEF (`lockedHint` du `fieldset`).
                        div()
                            .id(("plugin-uninstall-lock", index))
                            .ml_auto()
                            .when(locked, |slot| slot.tooltip(tip(t!("adminPlugins:lockedHint"))))
                            .child(
                                Button::new(("plugin-uninstall", index), t!("adminPlugins:uninstall"))
                                    .variant(ButtonVariant::Danger)
                                    .icon(Icon::Trash)
                                    .disabled(busy)
                                    .on_click(
                                        cx.listener(move |page, _, _, cx| {
                                            page.confirm_uninstall(&uninstall_target, cx)
                                        }),
                                    ),
                            ),
                    ),
            )
    }
}
