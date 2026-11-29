//! Admin › Téléchargements (`AdminDownloads.tsx`) : les droits de chaque compte — garder hors
//! ligne, la version allégée — par deux interrupteurs. Lecture et écriture par `admin.call`
//! (`/api/admin/downloads/users`). Avant eux, le plafond de débit (`bandwidth`, REC-22).
use std::collections::HashSet;

use gpui::{
    AnyView, App, AppContext, Context, FontWeight, InteractiveElement, IntoElement, ParentElement, Render, Styled,
    Window, div, prelude::FluentBuilder, px,
};
use serde_json::{Value, json};
use tentacle_client::{AdminAnswer, AdminCallMethod, AdminIntent, Client, Refused};
use tentacle_gpui_kit::engine::{Loadable, Resource};
use tentacle_gpui_kit::{bench, engine, t, theme};

use crate::kit::{self, Header, Tone};
use crate::switch::switch;

const RIGHTS: [(&str, &str); 2] = [
    ("enableContentDownloading", "admin:rightDownload"),
    ("enableMediaConversion", "admin:rightLight"),
];

pub struct DownloadsPage {
    bandwidth: AnyView,
    users: Resource<Value>,
    busy: Option<String>,
    /// Les interrupteurs touchés : eux seuls glissent.
    moved: HashSet<String>,
    notice: Option<(String, bool)>,
}

pub fn page(window: &mut Window, cx: &mut App) -> AnyView {
    let bandwidth = crate::bandwidth::card(window, cx);
    cx.new(|cx| DownloadsPage::new(bandwidth, cx)).into()
}

async fn load(client: Client) -> Result<Value, Refused> {
    let intent = AdminIntent::Call {
        method: AdminCallMethod::Get,
        path: "/api/admin/downloads/users".to_owned(),
        body: None,
    };
    match client.ask(intent).await? {
        AdminAnswer::Call(value) => Ok(value),
        _ => Err(Refused::internal()),
    }
}

fn flag(value: &Value, key: &str) -> bool {
    value.get(key) == Some(&Value::Bool(true))
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or("")
}

impl DownloadsPage {
    fn new(bandwidth: AnyView, cx: &mut Context<Self>) -> Self {
        Self {
            bandwidth,
            users: Resource::load(cx, |page| &mut page.users, load),
            busy: None,
            moved: HashSet::new(),
            notice: None,
        }
    }

    fn toggle(&mut self, user_id: String, field: &'static str, on: bool, cx: &mut Context<Self>) {
        let key = format!("{user_id}:{field}");
        self.busy = Some(key.clone());
        self.moved.insert(key);
        // Le geste se voit tout de suite ; la relecture confirme.
        if let Some(Value::Array(users)) = self.users.get().cloned().as_mut() {
            for user in users.iter_mut() {
                if text(user, "id") == user_id {
                    user[field] = Value::Bool(on);
                }
            }
            self.users.set(Value::Array(users.clone()));
        }
        let client = engine::client(cx);
        cx.spawn(async move |page, cx| {
            let intent = AdminIntent::Call {
                method: AdminCallMethod::Put,
                path: format!("/api/admin/downloads/users/{user_id}"),
                body: Some(json!({ field: on })),
            };
            let ok = matches!(client.ask(intent).await, Ok(AdminAnswer::Call(_)));
            let _ = page.update(cx, |page, cx| {
                page.busy = None;
                page.notice = Some(if ok {
                    (t!("admin:downloadsSaved"), false)
                } else {
                    (t!("admin:downloadsSaveError"), true)
                });
                page.users.reload(cx, |page| &mut page.users, load);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
}

impl Render for DownloadsPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let header = Header::new(t!("admin:downloadsTitle")).description(t!("admin:downloadsDescription"));
        // `AdminSection scope="user"` : la pastille « Par compte » à côté du titre (REC-22).
        let mut section = crate::form::scoped_header(
            t!("admin:downloadsRightsTitle"),
            Some(t!("admin:downloadsIntro")),
            crate::form::user_scope(),
            false,
        );
        if let Some((said, refused)) = &self.notice {
            section = section.child(
                div()
                    .px(px(20.0))
                    .pt(px(12.0))
                    .text_size(px(14.0))
                    .text_color(if *refused { p.status_error_fg } else { p.text_secondary })
                    .child(said.clone()),
            );
        }
        let list = match self.users.state().clone() {
            Loadable::Loading => div()
                .px(px(20.0))
                .py(px(16.0))
                .text_size(px(14.0))
                .text_color(p.text_tertiary)
                .child(t!("common:loading")),
            Loadable::Ready(Value::Array(users)) => {
                // `px-5 pb-5 pt-4` puis `space-y-2` : une tuile par compte.
                let mut list = div()
                    .px(px(20.0))
                    .pb(px(20.0))
                    .pt(px(16.0))
                    .flex()
                    .flex_col()
                    .gap(px(8.0));
                for user in &users {
                    let id = text(user, "id").to_owned();
                    let libraries = if flag(user, "enableAllFolders") {
                        t!("admin:downloadsAllLibraries")
                    } else {
                        t!(
                            "admin:downloadsSomeLibraries",
                            count = user.get("enabledFoldersCount").and_then(Value::as_u64).unwrap_or(0)
                        )
                    };
                    let mut row = div()
                        .id(gpui::ElementId::Name(format!("dl-row-{id}").into()))
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(12.0))
                        .rounded(px(16.0))
                        .bg(p.surface_2)
                        .hover(|style| style.bg(theme::palette().surface_3))
                        .px(px(16.0))
                        .py(px(12.0))
                        .child(
                            div()
                                .min_w_0()
                                .flex_1()
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(8.0))
                                        .text_size(px(14.0))
                                        .line_height(px(20.0))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(p.text_primary)
                                        .child(text(user, "name").to_owned())
                                        .when(flag(user, "isAdministrator"), |name| {
                                            name.child(kit::pill(Tone::Neutral, t!("admin:adminBadge"), true))
                                        }),
                                )
                                .child(
                                    div()
                                        .mt(px(2.0))
                                        .text_size(px(12.0))
                                        .line_height(px(16.0))
                                        .text_color(p.text_tertiary)
                                        .child(libraries),
                                ),
                        );
                    for (field, label) in RIGHTS {
                        let key = format!("{id}:{field}");
                        let on = flag(user, field);
                        let target = id.clone();
                        row = row.child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.0))
                                .text_size(px(12.0))
                                .line_height(px(16.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(p.text_tertiary)
                                .child(t!(label))
                                .child(switch(
                                    gpui::ElementId::Name(format!("dl-{key}").into()),
                                    on,
                                    self.busy.as_deref() == Some(key.as_str()),
                                    self.moved.contains(&key),
                                    cx.listener(move |page, _, _, cx| page.toggle(target.clone(), field, !on, cx)),
                                )),
                        );
                    }
                    list = list.child(row);
                }
                list
            }
            _ => div()
                .px(px(20.0))
                .py(px(16.0))
                .text_size(px(14.0))
                .text_color(p.status_error_fg)
                .child(t!("admin:downloadsLoadError")),
        };
        div()
            .children(bench::probe("admin.downloads"))
            .child(header.render())
            .child(kit::body().child(self.bandwidth.clone()).child(section.child(list)))
    }
}
