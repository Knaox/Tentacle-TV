//! Les gestes de la page Plugins (`usePluginActions`, `useSourceActions`) : actualiser le catalogue,
//! installer, mettre à jour, activer, désinstaller (confirmé) ; activer ou retirer une source
//! (confirmé). Chaque geste dit son résultat, puis la page se relit.
use gpui::{App, AppContext, Context};
use serde_json::{Value, json};
use tentacle_client::AdminCallMethod;
use tentacle_gpui_kit::components::{modal, toast};
use tentacle_gpui_kit::{engine, t};

use super::{PluginsPage, text};
use crate::remote::call;

impl PluginsPage {
    /// Le nom propre d'une extension installée, d'après le registre gardé par la page (D-46).
    pub(super) fn proper(&self, plugin: &Value) -> String {
        let market = self.data.get().map_or(&[][..], |data| data.market.as_slice());
        super::installed_name(plugin, market)
    }

    /// Un appel, puis la relecture ; `done` reçoit la réponse (`None` : refusé). Une réponse qui
    /// annonce un redémarrage du serveur (`restartScheduled`) le fait suivre, au nom de `label`.
    #[allow(clippy::too_many_arguments)]
    fn act(
        &mut self,
        key: String,
        label: Option<String>,
        method: AdminCallMethod,
        path: String,
        body: Option<Value>,
        cx: &mut Context<Self>,
        done: impl FnOnce(Option<Value>, &mut App) + 'static,
    ) {
        if self.busy.is_some() {
            return;
        }
        self.busy = Some(key);
        let client = engine::client(cx);
        cx.spawn(async move |page, cx| {
            let answer = call(&client, method, &path, body).await.ok();
            let _ = page.update(cx, |page, cx| {
                page.busy = None;
                if let Some(scheduled) = answer.as_ref().filter(|answer| super::flag(answer, "restartScheduled")) {
                    let boot_id = scheduled.get("bootId").and_then(Value::as_str).map(str::to_owned);
                    page.begin_restart(boot_id, label, cx);
                }
                done(answer, cx);
                page.reload(cx);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(super) fn refresh(&mut self, cx: &mut Context<Self>) {
        self.refreshing = true;
        let client = engine::client(cx);
        cx.spawn(async move |page, cx| {
            let answer = call(&client, AdminCallMethod::Post, "/api/plugins/sources/refresh", None).await;
            let _ = page.update(cx, |page, cx| {
                page.refreshing = false;
                match answer {
                    Ok(result) => {
                        let number = |key: &str| result.get(key).and_then(Value::as_u64).unwrap_or(0);
                        let mut said = t!(
                            "adminPlugins:refreshDone",
                            count = number("plugins"),
                            sources = number("refreshed")
                        );
                        if number("failed") > 0 {
                            said = format!(
                                "{said} {}",
                                t!("adminPlugins:refreshFailedSources", count = number("failed"))
                            );
                        }
                        toast::show(cx, said);
                    }
                    Err(_) => toast::failed(cx, t!("adminPlugins:failedRefresh")),
                }
                page.reload(cx);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(super) fn install(&mut self, entry: &Value, cx: &mut Context<Self>) {
        let name = super::market_name(entry);
        let body = json!({
            "pluginId": text(entry, "pluginId"),
            "version": text(entry, "version"),
            "sourceId": text(entry, "sourceId"),
        });
        let key = format!("install:{}", text(entry, "pluginId"));
        self.act(
            key,
            Some(name.clone()),
            AdminCallMethod::Post,
            "/api/plugins/install".to_owned(),
            Some(body),
            cx,
            move |answer, cx| {
                toast::show(
                    cx,
                    match answer {
                        Some(_) => t!("adminPlugins:toastInstalled", name = name),
                        None => t!("adminPlugins:failedInstall"),
                    },
                )
            },
        );
    }

    pub(super) fn update(&mut self, plugin: &Value, cx: &mut Context<Self>) {
        let name = self.proper(plugin);
        let key = format!("update:{}", text(plugin, "pluginId"));
        let path = format!("/api/plugins/{}/update", text(plugin, "id"));
        self.act(
            key,
            Some(name.clone()),
            AdminCallMethod::Post,
            path,
            None,
            cx,
            move |answer, cx| {
                toast::show(
                    cx,
                    match answer {
                        Some(_) => t!("adminPlugins:toastUpdated", name = name),
                        None => t!("adminPlugins:failedUpdate"),
                    },
                )
            },
        );
    }

    pub(super) fn toggle(&mut self, plugin: &Value, cx: &mut Context<Self>) {
        let key = format!("toggle:{}", text(plugin, "pluginId"));
        self.moved.push(key.clone());
        let path = format!("/api/plugins/{}/toggle", text(plugin, "id"));
        let label = Some(self.proper(plugin));
        self.act(key, label, AdminCallMethod::Put, path, None, cx, |answer, cx| {
            if answer.is_none() {
                toast::failed(cx, t!("adminPlugins:failedToggle"));
            }
        });
    }

    pub(super) fn confirm_uninstall(&mut self, plugin: &Value, cx: &mut Context<Self>) {
        let restarts = plugin.pointer("/restartsOn/uninstall") == Some(&Value::Bool(true));
        let name = self.proper(plugin);
        let target = plugin.clone();
        let weak = cx.entity().downgrade();
        modal::open(cx, 400.0, move |_, cx| {
            cx.new(|_| crate::confirm::Confirm {
                title: t!("adminPlugins:confirmUninstall", name = name.clone()),
                body: t!(if restarts {
                    "adminPlugins:uninstallBodyRestart"
                } else {
                    "adminPlugins:uninstallBody"
                }),
                confirm: t!("adminPlugins:uninstall"),
                on_confirm: Box::new(move |cx: &mut App| {
                    let target = target.clone();
                    let _ = weak.update(cx, |page, cx| page.uninstall(&target, cx));
                }),
            })
            .into()
        });
    }

    fn uninstall(&mut self, plugin: &Value, cx: &mut Context<Self>) {
        let name = self.proper(plugin);
        let key = format!("uninstall:{}", text(plugin, "pluginId"));
        let path = format!("/api/plugins/{}", text(plugin, "id"));
        self.act(
            key,
            Some(name.clone()),
            AdminCallMethod::Delete,
            path,
            None,
            cx,
            move |answer, cx| {
                toast::show(
                    cx,
                    match answer {
                        Some(_) => t!("adminPlugins:toastUninstalled", name = name),
                        None => t!("adminPlugins:failedUninstall"),
                    },
                )
            },
        );
    }

    pub(super) fn toggle_source(&mut self, source: &Value, cx: &mut Context<Self>) {
        let key = format!("toggleSource:{}", text(source, "id"));
        self.moved.push(key.clone());
        let path = format!("/api/plugins/sources/{}/toggle", text(source, "id"));
        self.act(key, None, AdminCallMethod::Put, path, None, cx, |answer, cx| {
            if answer.is_none() {
                toast::failed(cx, t!("adminPlugins:failedToggleSource"));
            }
        });
    }

    pub(super) fn confirm_remove_source(&mut self, source: &Value, cx: &mut Context<Self>) {
        let name = text(source, "name").to_owned();
        let target = source.clone();
        let weak = cx.entity().downgrade();
        modal::open(cx, 400.0, move |_, cx| {
            cx.new(|_| crate::confirm::Confirm {
                title: t!("adminPlugins:confirmRemoveSource", name = name.clone()),
                body: t!("adminPlugins:removeSourceBody"),
                confirm: t!("adminPlugins:remove"),
                on_confirm: Box::new(move |cx: &mut App| {
                    let target = target.clone();
                    let _ = weak.update(cx, |page, cx| page.remove_source(&target, cx));
                }),
            })
            .into()
        });
    }

    fn remove_source(&mut self, source: &Value, cx: &mut Context<Self>) {
        let name = text(source, "name").to_owned();
        let key = format!("removeSource:{}", text(source, "id"));
        let path = format!("/api/plugins/sources/{}", text(source, "id"));
        self.act(key, None, AdminCallMethod::Delete, path, None, cx, move |answer, cx| {
            toast::show(
                cx,
                match answer {
                    Some(_) => t!("adminPlugins:sourceRemoved", name = name),
                    None => t!("adminPlugins:failedRemoveSource"),
                },
            )
        });
    }
}
