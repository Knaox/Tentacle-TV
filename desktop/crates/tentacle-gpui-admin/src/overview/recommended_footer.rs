//! Le pied d'une carte d'extension recommandée (`RecommendedPluginCard`) : le geste suivant selon
//! où elle en est — installer, activer, la régler sur sa page, l'ouvrir —, et ce que fait le geste.
use gpui::{App, Context, ParentElement, Styled, div, px};
use serde_json::{Value, json};
use tentacle_client::{AdminButtonStatus, AdminCallMethod};
use tentacle_gpui_kit::components::{Button, ButtonVariant, skeleton, toast};
use tentacle_gpui_kit::engine;
use tentacle_gpui_kit::{Icon, icon, route, t, theme};

use super::recommended::{RecommendedSection, load};
use super::recommended_model::{Recommended, Status, admin_path, main_path};
use crate::plugins::text;
use crate::remote::call;
use crate::sessions::pills::{PillTone, action_pill};

/// Un lien de la carte (`btn btn-soft btn-sm`), seulement vers une page que le bureau connaît.
fn link(id: String, glyph: Option<Icon>, label: String, path: String, cx: &App) -> Option<Button> {
    // `knows` lit le chemin seul, sans `?tab=…`.
    route::knows(path.split('?').next().unwrap_or(&path), cx).then(|| {
        let button = Button::new(id, label).variant(ButtonVariant::Soft);
        let button = match glyph {
            Some(glyph) => button.icon(glyph),
            None => button,
        };
        button.on_click(move |_, _, cx| route::navigate(path.as_str(), cx))
    })
}

pub(super) fn line(text: String, color: gpui::Rgba) -> gpui::Div {
    div().text_size(px(14.0)).text_color(color).child(text)
}

impl RecommendedSection {
    /// Un geste, sa phrase, puis la relecture (la vue d'ensemble et Plugins lisent le même serveur).
    fn act(
        &mut self,
        key: String,
        method: AdminCallMethod,
        path: String,
        body: Option<Value>,
        (ok, ko): (String, String),
        cx: &mut Context<Self>,
    ) {
        if self.busy.is_some() {
            return;
        }
        self.busy = Some(key);
        let client = engine::client(cx);
        cx.spawn(async move |section, cx| {
            let answer = call(&client, method, &path, body).await;
            let _ = section.update(cx, |section, cx| {
                section.busy = None;
                if answer.is_ok() {
                    if !ok.is_empty() {
                        toast::show(cx, ok);
                    }
                } else {
                    toast::show(cx, ko);
                }
                section.lists.reload(cx, |section| &mut section.lists, load);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn pill_status(&self, key: &str) -> AdminButtonStatus {
        if self.busy.as_deref() == Some(key) {
            AdminButtonStatus::Busy
        } else {
            AdminButtonStatus::Idle
        }
    }

    pub(super) fn footer(
        &self,
        rec: &Recommended,
        state: &Status,
        name: &str,
        cx: &mut Context<Self>,
    ) -> Option<gpui::Div> {
        let p = theme::palette();
        let id = rec.plugin_id.as_str();
        let row = || div().flex().flex_wrap().items_center().gap(px(12.0));
        let manage = |cx: &App| {
            link(
                format!("rec-manage-{id}"),
                None,
                t!("adminRecommended:manage"),
                "/admin/plugins".into(),
                cx,
            )
        };
        Some(match state {
            Status::Loading => div().child(skeleton(("rec-wait", 0usize), px(160.0), px(32.0), theme::RADIUS_PILL)),
            Status::CatalogError => line(t!("adminRecommended:catalogError"), p.text_tertiary),
            Status::NotFound => row()
                .child(line(t!("adminRecommended:notFound"), p.text_tertiary))
                .children(link(
                    format!("rec-sources-{id}"),
                    None,
                    t!("adminRecommended:showSources"),
                    "/admin/plugins?tab=sources".into(),
                    cx,
                )),
            Status::Missing(entry) => {
                let key = format!("install:{id}");
                let body = json!({
                    "pluginId": text(entry, "pluginId"),
                    "version": text(entry, "version"),
                    "sourceId": text(entry, "sourceId"),
                });
                let (ok, ko) = (
                    t!("adminPlugins:toastInstalled", name = name.to_owned()),
                    t!("adminPlugins:failedInstall"),
                );
                let weak = cx.entity().downgrade();
                let blocked = self.busy.is_some();
                row().child(action_pill(
                    ("rec-install", 0usize),
                    Some(Icon::DownloadSimple),
                    t!("adminRecommended:install", name = name.to_owned()),
                    PillTone::Brand,
                    self.pill_status(&key),
                    true,
                    (Some(t!("adminRecommended:installing")), None, None),
                    move |_, _, cx: &mut App| {
                        if blocked {
                            return;
                        }
                        let (key, body, ok, ko) = (key.clone(), body.clone(), ok.clone(), ko.clone());
                        let _ = weak.update(cx, |section, cx| {
                            section.act(
                                key,
                                AdminCallMethod::Post,
                                "/api/plugins/install".into(),
                                Some(body),
                                (ok, ko),
                                cx,
                            )
                        });
                    },
                ))
            }
            Status::Disabled(plugin) => {
                let key = format!("toggle:{id}");
                let path = format!("/api/plugins/{}/toggle", text(plugin, "id"));
                let weak = cx.entity().downgrade();
                let blocked = self.busy.is_some();
                row().child(action_pill(
                    ("rec-enable", 0usize),
                    None,
                    t!("adminRecommended:enable"),
                    PillTone::Brand,
                    self.pill_status(&key),
                    true,
                    (Some(t!("adminRecommended:enabling")), None, None),
                    move |_, _, cx: &mut App| {
                        if blocked {
                            return;
                        }
                        let (key, path) = (key.clone(), path.clone());
                        let _ = weak.update(cx, |section, cx| {
                            let ko = t!("adminPlugins:failedToggle");
                            section.act(key, AdminCallMethod::Put, path, None, (String::new(), ko), cx)
                        });
                    },
                ))
            }
            Status::Restart(_) => line(t!("adminRecommended:restartBody"), p.text_tertiary),
            Status::Failed(_) => row()
                .child(line(t!("adminRecommended:failedBody"), p.status_error_fg))
                .children(manage(cx)),
            // Le formulaire déclaré n'est pas encore porté : sa page de réglages, sinon Plugins.
            Status::Setup(plugin) => {
                let own = admin_path(plugin).and_then(|path| {
                    link(
                        format!("rec-configure-{id}"),
                        Some(Icon::SlidersHorizontal),
                        t!("adminRecommended:configure"),
                        path,
                        cx,
                    )
                });
                row().children(own.or_else(|| manage(cx)))
            }
            Status::Ready(plugin) => row()
                .child(
                    div()
                        .mr(px(4.0))
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .text_size(px(14.0))
                        .text_color(p.status_success_fg)
                        .child(icon(Icon::Check, px(15.0), p.status_success_fg))
                        .child(t!("adminRecommended:readyBody")),
                )
                .children(main_path(plugin).and_then(|path| {
                    link(
                        format!("rec-open-{id}"),
                        None,
                        t!("adminRecommended:open", name = name.to_owned()),
                        path,
                        cx,
                    )
                }))
                .children(admin_path(plugin).and_then(|path| {
                    link(
                        format!("rec-settings-{id}"),
                        Some(Icon::SlidersHorizontal),
                        t!("adminRecommended:settings"),
                        path,
                        cx,
                    )
                })),
        })
    }
}
