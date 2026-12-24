//! Admin › Plugins (`AdminPlugins.tsx`) : « Actualiser le catalogue », puis trois onglets — les
//! installés, le marketplace (ce que publient les sources), les sources. Tout par `admin.call`
//! (`/api/plugins…`), le serveur juge les droits. L'onglet de départ se lit dans `?tab=`.
//! Au-dessus des onglets, le redémarrage du serveur (`restart_panel`).
//! Le marketplace se cherche et se filtre par catégorie (`catalog`) ; « Détails » ouvre la fiche
//! d'un plugin (`detail`, ses notes de version : `changelog`). La page de réglages d'une extension
//! est la route `/admin/plugins/:pluginId` (le pont des vues, `ext-vues`).
mod actions;
mod add_source;
mod card_parts;
mod catalog;
mod changelog;
mod detail;
mod extension_page;
mod installed;
mod market;
mod market_bar;
mod restart;
mod restart_panel;
mod sources;
mod tabs;

pub use extension_page::extension_page;
pub(crate) use sources::plain_pill;

use gpui::{AnyView, App, AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Window, div, px};
use serde_json::Value;
use tentacle_client::{AdminCallMethod, Client, Refused};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, InputEvent, InputState, skeleton};
use tentacle_gpui_kit::engine::{Loadable, QueryKey, Resource};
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
    /// Les outils du serveur dont l'autorisation part (`tool:<id>:<outil>` → le sens voulu).
    tool_saving: std::collections::HashMap<String, bool>,
    /// Les autorisations refusées (le mot sous l'interrupteur).
    tool_failed: Vec<String>,
}

pub fn page(window: &mut Window, cx: &mut App) -> AnyView {
    let current = route::current(cx);
    let tab = TABS
        .into_iter()
        .find(|tab| current.query_value("tab") == Some(*tab))
        .unwrap_or("installed");
    refresh_extension_pages(cx);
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
            data: Resource::remembered(
                cx,
                QueryKey::new("admin.plugins", &()),
                |page: &mut PluginsPage| &mut page.data,
                load,
            ),
            tab,
            busy: None,
            refreshing: false,
            moved: Vec::new(),
            restart: restart::RestartPhase::Idle,
            restarting: false,
            tool_saving: Default::default(),
            tool_failed: Vec::new(),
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

/// G-3 : la liste des pages d'extension de l'app se RELIT (l'action nommée du pont des vues, sans
/// dépendre de sa crate), comme `refreshPlugins()` de CEF — à l'ouverture de cette page, après
/// chaque geste et au retour du serveur. Sans elle, « Configurer » d'une extension allumée, mise à
/// jour ou revenue depuis l'ouverture de la session menait à une page que l'app ne connaissait pas.
pub(crate) fn refresh_extension_pages(cx: &mut App) {
    if let Ok(action) = cx.build_action("extensions::Refresh", None) {
        cx.defer(move |cx| cx.dispatch_action(action.as_ref()));
    }
}

impl PluginsPage {
    pub(super) fn reload(&mut self, cx: &mut Context<Self>) {
        self.data.reload(cx, |page| &mut page.data, load);
        refresh_extension_pages(cx);
    }
}

impl Render for PluginsPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let refresh = Button::new(
            "plugins-refresh",
            t!(if self.refreshing {
                "adminPlugins:refreshing"
            } else {
                "adminPlugins:refreshCatalog"
            }),
        )
        .icon(Icon::ArrowsClockwise)
        .size(ButtonSize::Small)
        .variant(ButtonVariant::Soft)
        .disabled(self.refreshing)
        .on_click(cx.listener(|page, _, _, cx| page.refresh(cx)));
        let header = Header::new(t!("adminPlugins:pageTitle"))
            .description(t!("adminPlugins:subtitle"))
            .action(refresh)
            .render(window);
        let data = self.data.get().cloned();
        let body = match (&data, self.data.state()) {
            (Some(data), _) => match self.tab {
                "marketplace" => self.market_tab(data, window, cx),
                "sources" => self.sources_tab(data, cx),
                _ => self.installed_tab(data, window, cx),
            },
            (None, Loadable::Failed(_)) => kit::notice(Tone::Error, None, t!("adminPlugins:loadInstalledError")).child(
                Button::new("plugins-retry", t!("common:retry"))
                    .variant(ButtonVariant::Soft)
                    .on_click(cx.listener(|page, _, _, cx| page.reload(cx))),
            ),
            _ => div()
                .flex()
                .gap(crate::pan::BETWEEN)
                .child(skeleton("plugins-wait-1", px(400.0), px(230.0), px(18.0)))
                .child(skeleton("plugins-wait-2", px(400.0), px(230.0), px(18.0))),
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
