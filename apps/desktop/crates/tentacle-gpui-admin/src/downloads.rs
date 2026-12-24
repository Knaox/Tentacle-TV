//! Admin › Téléchargements (`AdminDownloads.tsx`) : les droits de chaque compte — garder hors
//! ligne, la version allégée — par deux interrupteurs. Lecture et écriture par `admin.call`
//! (`/api/admin/downloads/users`). Avant eux, le plafond de débit (`bandwidth`, REC-22).
use std::collections::HashSet;

use gpui::{
    AnyView, App, AppContext, Context, Div, IntoElement, ParentElement, Render, Styled, Window, div,
    prelude::FluentBuilder, px,
};
use serde_json::{Value, json};
use tentacle_client::{AdminAnswer, AdminCallMethod, AdminIntent, Client, Refused};
use tentacle_gpui_kit::engine::{Loadable, QueryKey, Resource};
use tentacle_gpui_kit::{bench, engine, t, theme};

use crate::kit::{self, Header, Tone};
use crate::pan;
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
            users: Resource::remembered(cx, QueryKey::new("admin.downloads", &()), |page| &mut page.users, load),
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

impl DownloadsPage {
    /// Un compte : ses bibliothèques, et ses deux droits.
    fn account(&self, user: &Value, cx: &mut Context<Self>) -> Div {
        let id = text(user, "id").to_owned();
        let name = text(user, "name").to_owned();
        let libraries = if flag(user, "enableAllFolders") {
            t!("admin:downloadsAllLibraries")
        } else {
            t!(
                "admin:downloadsSomeLibraries",
                count = user.get("enabledFoldersCount").and_then(Value::as_u64).unwrap_or(0)
            )
        };
        let rights = RIGHTS.map(|(field, label)| {
            let key = format!("{id}:{field}");
            let on = flag(user, field);
            let target = id.clone();
            div()
                .flex()
                .items_center()
                .gap(px(10.0))
                .child(pan::hint(t!(label)))
                .child(switch(
                    gpui::ElementId::Name(format!("dl-{key}").into()),
                    on,
                    self.busy.as_deref() == Some(key.as_str()),
                    self.moved.contains(&key),
                    cx.listener(move |page, _, _, cx| page.toggle(target.clone(), field, !on, cx)),
                ))
        });
        let body = div()
            .min_w_0()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(pan::name(name.clone()).truncate())
                    .when(flag(user, "isAdministrator"), |line| {
                        line.child(kit::pill(Tone::Neutral, t!("admin:adminBadge"), true))
                    }),
            )
            .child(pan::hint(libraries));
        pan::line_with(
            Some(kit::face(&name, 38.0).into_any_element()),
            body,
            Some(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(22.0))
                    .children(rights)
                    .into_any_element(),
            ),
        )
    }
}

impl Render for DownloadsPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let header = Header::new(t!("admin:downloadsTitle")).description(t!("admin:downloadsDescription"));
        let said = |text: String, refused: bool| {
            let ink = if refused { p.status_error_fg } else { p.text_secondary };
            pan::hint(text).pt(px(8.0)).text_color(ink)
        };
        let list = match self.users.state().clone() {
            Loadable::Loading => pan::hint(t!("common:loading")).py(px(14.0)),
            Loadable::Ready(Value::Array(users)) if users.is_empty() => pan::hint(t!("admin:noUsers")).py(px(14.0)),
            Loadable::Ready(Value::Array(users)) => {
                pan::lines(users.iter().map(|user| self.account(user, cx).into_any_element()))
            }
            _ => said(t!("admin:downloadsLoadError"), true).pb(px(14.0)),
        };
        let rights = pan::pan()
            .pb(px(10.0))
            .child(pan::pan_title(
                t!("admin:downloadsRightsTitle"),
                Some(crate::form::user_scope().into_any_element()),
            ))
            .child(pan::hint(t!("admin:downloadsIntro")).max_w(px(640.0)))
            .children(self.notice.clone().map(|(text, refused)| said(text, refused)))
            .child(list);
        div()
            .relative()
            .children(bench::probe("admin.downloads"))
            .child(header.render(window))
            .child(kit::body().child(self.bandwidth.clone()).child(rights))
    }
}
