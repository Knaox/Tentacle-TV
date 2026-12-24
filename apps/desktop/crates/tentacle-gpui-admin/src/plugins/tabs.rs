//! Les onglets de la page Plugins : les installés, le catalogue, les dépôts, chacun avec son nombre.
use gpui::{Context, IntoElement, ParentElement, Styled, div, px};
use tentacle_gpui_kit::components::Segmented;
use tentacle_gpui_kit::t;

use super::{PluginsData, PluginsPage, TABS};

impl PluginsPage {
    pub(super) fn tabs(&self, data: Option<&PluginsData>, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let page = cx.entity().downgrade();
        let mut tabs = Segmented::new("plugins-tabs").selected(self.tab);
        for tab in TABS {
            let count = data.map(|data| match tab {
                "installed" => data.installed.len(),
                "marketplace" => data.market.len(),
                _ => data.sources.len(),
            });
            let label = t!(match tab {
                "installed" => "adminPlugins:tabInstalled",
                "marketplace" => "adminPlugins:tabMarketplace",
                _ => "adminPlugins:tabSources",
            });
            tabs = tabs.option(tab, count.map_or(label.clone(), |count| format!("{label} {count}")));
        }
        div().mb(px(16.0)).flex().child(tabs.on_select(move |key, _, cx| {
            let Some(tab) = TABS.into_iter().find(|tab| *tab == key) else {
                return;
            };
            let _ = page.update(cx, |page, cx| {
                page.tab = tab;
                cx.notify();
            });
        }))
    }
}
