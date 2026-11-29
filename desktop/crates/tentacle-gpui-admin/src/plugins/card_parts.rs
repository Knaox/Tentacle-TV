//! Les PARTIES de la carte d'une extension installée, comme CEF (`InstalledPluginCard`,
//! `PluginIcon`, `ServerModulePill`, `PluginToolGrants`) : la tuile (l'icône de sa navigation,
//! sinon son monogramme), la ligne d'identité (identifiant en chasse fixe, version, date
//! d'installation), la pastille du module serveur, les OUTILS du serveur qu'elle demande.
use gpui::{Context, Div, FontWeight, ParentElement, Styled, div, prelude::FluentBuilder, px};
use serde_json::{Value, json};
use tentacle_client::AdminCallMethod;
use tentacle_gpui_kit::{Icon, engine, icon, t, theme};

use super::{PluginsPage, flag, text};
use crate::kit::{self, Tone};
use crate::remote::call;
use crate::switch::switch;

/// L'icône Lucide qu'une extension nomme dans sa navigation (`navIconName`), en Phosphor du kit —
/// la table des icônes du manifeste (la même que celle des pages d'extension, `look::glyph`).
fn nav_glyph(name: &str) -> Option<Icon> {
    Some(match name {
        "bell" => Icon::Bell,
        "calendar" => Icon::CalendarBlank,
        "clock" => Icon::Clock,
        "compass" => Icon::Compass,
        "film" => Icon::FilmStrip,
        "heart" => Icon::Heart,
        "inbox" => Icon::Package,
        "layers" => Icon::Stack,
        "music" => Icon::MusicNotes,
        "search" => Icon::MagnifyingGlass,
        "server" => Icon::HardDrives,
        "settings" => Icon::Gear,
        "star" => Icon::Star,
        "tv" => Icon::Television,
        "users" => Icon::Users,
        _ => return None,
    })
}

/// L'icône de navigation d'une extension : celle de sa première page NON administrative.
fn nav_icon(plugin: &Value) -> Option<Icon> {
    let items = plugin.get("navItems")?.as_array()?;
    let item = items.iter().find(|item| !flag(item, "admin")).or(items.first())?;
    nav_glyph(text(item, "icon"))
}

/// La tuile (`PluginIcon`) : md 44, rayon 12, icône 20 ; `large` (la fiche) 64, rayon 16, icône 28 —
/// sur `surface-3`, l'icône de navigation ou les initiales.
pub(super) fn tile(plugin: &Value, name: &str, muted: bool, large: bool) -> Div {
    let p = theme::palette();
    let (side, radius, glyph_side, letters) = if large {
        (64.0, 16.0, 28.0, 24.0)
    } else {
        (44.0, 12.0, 20.0, 16.0)
    };
    let tile = div()
        .size(px(side))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(radius))
        .bg(p.surface_3)
        .when(muted, |tile| tile.opacity(0.6));
    match nav_icon(plugin) {
        Some(glyph) => tile.child(icon(glyph, px(glyph_side), p.text_primary)),
        None => tile
            .font_family(theme::FONT_DISPLAY)
            .font_weight(FontWeight::BOLD)
            .text_size(px(letters))
            .text_color(p.text_primary)
            .child(super::installed::initials(name)),
    }
}

/// `pluginId · vX · installé le …` : 12 sur 16, tertiaire, l'identifiant en chasse fixe.
pub(super) fn identity(plugin: &Value) -> Div {
    let p = theme::palette();
    let date = Some(text(plugin, "installedAt"))
        .filter(|iso| !iso.is_empty())
        .map(crate::text::format_day)
        .filter(|day| !day.is_empty());
    div()
        .mt(px(2.0))
        .flex()
        .items_baseline()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_size(px(12.0))
        .line_height(px(16.0))
        .text_color(p.text_tertiary)
        .child(
            div()
                .font_family(theme::FONT_MONO)
                .child(text(plugin, "pluginId").to_owned()),
        )
        .child(format!(" · v{}", text(plugin, "version")))
        .children(date.map(|date| format!(" · {}", t!("adminPlugins:installedOn", date = date))))
}

/// La pastille du module serveur (`ServerModulePill`) : rien sans module, ni refusé (l'encadré le dit).
pub(super) fn server_module_pill(plugin: &Value) -> Option<Div> {
    let module = plugin.get("serverModule")?;
    let state = text(module, "state");
    if state.is_empty() || state == "none" || module.get("refusal").is_some_and(|refusal| !refusal.is_null()) {
        return None;
    }
    let (tone, key) = if state == "failed" {
        (Tone::Error, "adminPlugins:serverModuleFailed")
    } else if flag(plugin, "restartRequired") {
        let key = if flag(plugin, "enabled") {
            "adminPlugins:serverModuleStartsOnRestart"
        } else {
            "adminPlugins:serverModuleStopsOnRestart"
        };
        (Tone::Warning, key)
    } else if state == "running" {
        (Tone::Info, "adminPlugins:serverModuleRunning")
    } else {
        (Tone::Neutral, "adminPlugins:serverModuleIdle")
    };
    Some(kit::pill(tone, t!(key), true))
}

/// La source d'une extension (`StatusPill dot={false}`) : l'officielle avec son bouclier, une autre par son nom.
pub(super) fn source_pill(source: &Value) -> Div {
    if flag(source, "official") {
        shield_pill(Tone::Neutral, t!("adminPlugins:official"))
    } else {
        super::plain_pill(Tone::Neutral, text(source, "name").to_owned())
    }
}

/// « Officiel » : la pastille sans point, précédée du bouclier (`ShieldCheck`, 12).
pub(super) fn shield_pill(tone: Tone, label: String) -> Div {
    let (fill, ink, _) = kit::tone_colors(tone);
    div()
        .h(px(24.0))
        .px(px(8.0))
        .flex()
        .items_center()
        .gap(px(6.0))
        .rounded(theme::RADIUS_PILL)
        .bg(fill)
        .text_size(px(11.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(ink)
        .child(icon(Icon::ShieldCheck, px(12.0), ink))
        .child(label)
}

impl PluginsPage {
    /// L'extension INSTALLÉE d'une entrée du marketplace (sa tuile prend l'icône de sa navigation).
    pub(super) fn installed_twin(&self, entry: &Value) -> Value {
        self.data
            .get()
            .and_then(|data| {
                data.installed
                    .iter()
                    .find(|plugin| text(plugin, "pluginId") == text(entry, "pluginId"))
            })
            .cloned()
            .unwrap_or_else(|| entry.clone())
    }

    /// « Outils du serveur » (`PluginToolGrants`) : un interrupteur par outil que l'extension isolée
    /// demande, fermé tant que l'administrateur ne l'a pas permis. Rien sans `runtimeTools`.
    pub(super) fn tool_grants(&self, index: usize, plugin: &Value, cx: &mut Context<Self>) -> Option<Div> {
        let tools = plugin
            .get("runtimeTools")?
            .as_array()
            .filter(|tools| !tools.is_empty())?;
        let p = theme::palette();
        let mut list = div().mt(px(8.0)).flex().flex_col().gap(px(12.0));
        for (row, entry) in tools.iter().enumerate() {
            let tool = text(entry, "tool").to_owned();
            let key = format!("tool:{}:{tool}", text(plugin, "id"));
            let granted = self.tool_saving.get(&key).copied().unwrap_or(flag(entry, "granted"));
            let failed = self.tool_failed.contains(&key);
            let (target, name) = (text(plugin, "id").to_owned(), tool.clone());
            list = list.child(
                div()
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
                                        div()
                                            .text_size(px(14.0))
                                            .line_height(px(20.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(p.text_primary)
                                            .child(t!("adminPlugins:toolGrantLabel", tool = tool.clone())),
                                    )
                                    .child(
                                        div()
                                            .mt(px(2.0))
                                            .text_size(px(12.0))
                                            .line_height(px(19.5))
                                            .text_color(p.text_tertiary)
                                            .child(t!("adminPlugins:toolGrantHint", tool = tool.clone())),
                                    ),
                            )
                            .child(div().pt(px(2.0)).child(switch(
                                ("plugin-tool", index * 16 + row),
                                granted,
                                self.tool_saving.contains_key(&key),
                                false,
                                cx.listener(move |page, _, _, cx| page.grant_tool(&target, &name, !granted, cx)),
                            ))),
                    )
                    .when(failed, |row| {
                        row.child(
                            div()
                                .mt(px(6.0))
                                .text_size(px(12.0))
                                .text_color(p.status_error_fg)
                                .child(t!("adminPlugins:toolGrantError")),
                        )
                    }),
            );
        }
        Some(
            div()
                .mt(px(12.0))
                .px(px(12.0))
                .py(px(10.0))
                .rounded(px(10.0))
                .bg(p.fill_faint)
                .child(kit::eyebrow(t!("adminPlugins:toolGrantTitle")))
                .child(list),
        )
    }

    /// `PUT /api/plugins/:id/tools/:tool` ; l'interrupteur suit le geste, la liste relue confirme.
    fn grant_tool(&mut self, id: &str, tool: &str, allowed: bool, cx: &mut Context<Self>) {
        let key = format!("tool:{id}:{tool}");
        if self.tool_saving.contains_key(&key) {
            return;
        }
        self.tool_saving.insert(key.clone(), allowed);
        self.tool_failed.retain(|failed| failed != &key);
        let client = engine::client(cx);
        let path = format!("/api/plugins/{id}/tools/{tool}");
        cx.spawn(async move |page, cx| {
            let answer = call(
                &client,
                AdminCallMethod::Put,
                &path,
                Some(json!({ "allowed": allowed })),
            )
            .await;
            let _ = page.update(cx, |page, cx| {
                page.tool_saving.remove(&key);
                if answer.is_err() {
                    page.tool_failed.push(key);
                }
                page.reload(cx);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
}
