//! Admin › Plugins (`AdminPlugins.tsx`) : « Actualiser le catalogue », puis trois onglets — les
//! installés, le marketplace (ce que publient les sources), les sources. Tout par `admin.call`
//! (`/api/plugins…`), le serveur juge les droits. L'onglet de départ se lit dans `?tab=`.
//! Au-dessus des onglets, le redémarrage du serveur (`restart_panel`).
//! Le marketplace se cherche et se filtre par catégorie (`catalog`) ; « Détails » ouvre la fiche
//! d'un plugin (`detail`, ses notes de version : `changelog`). La page de réglages d'une extension
//! est la route `/admin/plugins/:pluginId` (le pont des vues, `ext-vues`).
mod actions;
mod add_source;
mod catalog;
mod changelog;
mod detail;
mod installed;
mod market;
mod market_bar;
mod restart;
mod restart_panel;
mod sources;

pub(crate) use sources::plain_pill;

use gpui::{
    AnyView, App, AppContext, Context, Entity, FontWeight, InteractiveElement, IntoElement, ParentElement, Render,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
};
use serde_json::Value;
use tentacle_client::{AdminCallMethod, Client, Refused};
use tentacle_gpui_kit::components::{Button, ButtonVariant, InputEvent, InputState, skeleton};
use tentacle_gpui_kit::engine::{Loadable, Resource};
use tentacle_gpui_kit::{Icon, bench, route, t, theme};

use crate::kit::{self, Header, Tone};
use crate::remote::call;

const TABS: [&str; 3] = ["installed", "marketplace", "sources"];

#[derive(Clone)]
pub(crate) struct PluginsData {
    installed: Vec<Value>,
    market: Vec<Value>,
    sources: Vec<Value>,
}

pub struct PluginsPage {
    data: Resource<PluginsData>,
    tab: &'static str,
    /// Le geste en cours, par plugin ou par source (`install:<id>`, `toggleSource:<id>`…).
    busy: Option<String>,
    refreshing: bool,
    /// Les interrupteurs touchés : eux seuls glissent.
    moved: Vec<String>,
    /// Le suivi d'un redémarrage du serveur (`restart_panel`).
    restart: restart::RestartPhase,
    /// « Redémarrer maintenant » est parti, sa réponse n'est pas revenue.
    restarting: bool,
    /// La recherche du marketplace et sa catégorie (elles survivent à un passage par un autre onglet).
    market_query: Entity<InputState>,
    category: Option<String>,
}

pub fn page(window: &mut Window, cx: &mut App) -> AnyView {
    let current = route::current(cx);
    let tab = TABS
        .into_iter()
        .find(|tab| current.query_value("tab") == Some(*tab))
        .unwrap_or("installed");
    cx.new(|cx| {
        let market_query = cx.new(|cx| InputState::new(window, cx).placeholder(t!("adminPlugins:searchPlaceholder")));
        cx.subscribe(&market_query, |_, _, event: &InputEvent, cx| {
            if let InputEvent::Change = event {
                cx.notify();
            }
        })
        .detach();
        PluginsPage {
            market_query,
            category: None,
            data: Resource::load(cx, |page: &mut PluginsPage| &mut page.data, load),
            tab,
            busy: None,
            refreshing: false,
            moved: Vec::new(),
            restart: restart::RestartPhase::Idle,
            restarting: false,
        }
    })
    .into()
}

fn list(value: Value) -> Vec<Value> {
    match value {
        Value::Array(items) => items,
        _ => Vec::new(),
    }
}

async fn load(client: Client) -> Result<PluginsData, Refused> {
    Ok(PluginsData {
        installed: list(call(&client, AdminCallMethod::Get, "/api/plugins", None).await?),
        market: list(call(&client, AdminCallMethod::Get, "/api/plugins/marketplace", None).await?),
        sources: list(call(&client, AdminCallMethod::Get, "/api/plugins/sources", None).await?),
    })
}

/// D-46 : le NOM PROPRE d'une extension installée (celui de son manifeste), jamais le `name` réécrit avec le nom
/// d'onglet de l'administrateur ni son suffixe « — … » : le nom du registre (place de marché, même
/// `pluginId`) d'abord (`tentacle_client::names::proper_name`, règle du moteur).
pub(crate) fn installed_name(plugin: &Value, market: &[Value]) -> String {
    let id = text(plugin, "pluginId");
    let catalog = market
        .iter()
        .find(|entry| text(entry, "pluginId") == id)
        .map(|entry| text(entry, "name"));
    tentacle_client::names::proper_name(id, text(plugin, "name"), catalog)
}

/// D-46 : le nom propre d'une entrée de la place de marché (son nom de registre, forme courte).
pub(crate) fn market_name(entry: &Value) -> String {
    let name = text(entry, "name");
    tentacle_client::names::proper_name(text(entry, "pluginId"), name, Some(name))
}

pub(crate) fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or("")
}

pub(crate) fn flag(value: &Value, key: &str) -> bool {
    value.get(key) == Some(&Value::Bool(true))
}

impl PluginsPage {
    pub(super) fn reload(&mut self, cx: &mut Context<Self>) {
        self.data.reload(cx, |page| &mut page.data, load);
    }

    /// Les onglets (`Tabs` du kit d'administration) : pilules de 36, le compte dans sa pastille.
    fn tabs(&self, data: Option<&PluginsData>, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let mut row = div().mb(px(16.0)).flex().gap(px(8.0));
        for (index, tab) in TABS.into_iter().enumerate() {
            let on = tab == self.tab;
            let count = data.map(|data| match tab {
                "installed" => data.installed.len(),
                "marketplace" => data.market.len(),
                _ => data.sources.len(),
            });
            let label = match tab {
                "installed" => "adminPlugins:tabInstalled",
                "marketplace" => "adminPlugins:tabMarketplace",
                _ => "adminPlugins:tabSources",
            };
            row = row.child(
                div()
                    .id(("plugins-tab", index))
                    .h(px(36.0))
                    .pl(px(18.0))
                    .pr(px(12.0))
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .rounded(theme::RADIUS_PILL)
                    .text_size(px(14.0))
                    .cursor_pointer()
                    .when(on, |tab| {
                        tab.bg(p.surface_4)
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text_primary)
                    })
                    .when(!on, |tab| {
                        tab.bg(p.fill_faint)
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(p.text_secondary)
                            .hover(|style| style.text_color(theme::palette().text_primary))
                    })
                    .child(t!(label))
                    .children(count.map(|count| {
                        div()
                            .min_w(px(20.0))
                            .h(px(20.0))
                            .px(px(6.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(theme::RADIUS_PILL)
                            .bg(p.fill_soft)
                            .text_size(px(11.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(count.to_string())
                    }))
                    .on_click(cx.listener(move |page, _, _, cx| {
                        page.tab = tab;
                        cx.notify();
                    })),
            );
        }
        row
    }
}

impl Render for PluginsPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let refresh = Button::new(
            "plugins-refresh",
            t!(if self.refreshing {
                "adminPlugins:refreshing"
            } else {
                "adminPlugins:refreshCatalog"
            }),
        )
        .icon(Icon::ArrowsClockwise)
        .variant(ButtonVariant::Soft)
        .disabled(self.refreshing)
        .on_click(cx.listener(|page, _, _, cx| page.refresh(cx)));
        let header = Header::new(t!("adminPlugins:pageTitle"))
            .description(t!("adminPlugins:subtitle"))
            .action(refresh)
            .render();
        let data = self.data.get().cloned();
        let body = match (&data, self.data.state()) {
            (Some(data), _) => match self.tab {
                "marketplace" => self.market_tab(data, cx),
                "sources" => self.sources_tab(data, cx),
                _ => self.installed_tab(data, cx),
            },
            (None, Loadable::Failed(_)) => kit::notice(Tone::Error, None, t!("adminPlugins:loadInstalledError")).child(
                Button::new("plugins-retry", t!("common:retry"))
                    .variant(ButtonVariant::Soft)
                    .on_click(cx.listener(|page, _, _, cx| page.reload(cx))),
            ),
            _ => div()
                .flex()
                .gap(px(16.0))
                .child(skeleton("plugins-wait-1", px(520.0), px(208.0), theme::RADIUS_2XL))
                .child(skeleton("plugins-wait-2", px(520.0), px(208.0), theme::RADIUS_2XL)),
        };
        let restart = data.as_ref().and_then(|data| self.restart_panel(&data.installed, cx));
        div()
            .children(bench::probe("admin.plugins"))
            .child(header)
            .children(restart)
            .child(self.tabs(data.as_ref(), cx))
            .child(body)
    }
}
