//! Admin › Système (`AdminServicesPage section="system"`) : la carte du serveur Tentacle (version,
//! mise à jour), la base de données (moteur, version, taille, fichier), la zone de danger
//! (`danger.rs`). La base : `database.rs` ; sa migration depuis MariaDB : `migration.rs`.
use gpui::{AnyView, App, AppContext, Context, Div, IntoElement, ParentElement, Render, Styled, Window, div, px};
use serde_json::Value;
use tentacle_client::{AdminAnswer, AdminCallMethod, AdminIntent, AdminOverview, Client, Refused};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, skeleton};
use tentacle_gpui_kit::engine::{Loadable, QueryKey, Resource};
use tentacle_gpui_kit::{bench, t, theme};

use crate::kit::{self, Header};
use crate::migration::Remigrate;
use crate::pan;

pub struct SystemPage {
    overview: Resource<AdminOverview>,
    /// « Revérifier » en cours.
    checking: bool,
    status: Resource<Value>,
    remigrate: Remigrate,
}

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(SystemPage::new).into()
}

async fn overview(client: Client) -> Result<AdminOverview, Refused> {
    match client.ask(AdminIntent::Overview).await? {
        AdminAnswer::Overview(overview) => Ok(*overview),
        _ => Err(Refused::internal()),
    }
}

async fn status(client: Client) -> Result<Value, Refused> {
    let intent = AdminIntent::Call {
        method: AdminCallMethod::Get,
        path: "/api/admin/services".to_owned(),
        body: None,
    };
    match client.ask(intent).await? {
        AdminAnswer::Call(value) => Ok(value),
        _ => Err(Refused::internal()),
    }
}

impl SystemPage {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            overview: Resource::remembered(
                cx,
                QueryKey::new("admin.overview", &()),
                |page| &mut page.overview,
                overview,
            ),
            checking: false,
            status: Resource::remembered(cx, QueryKey::new("admin.status", &()), |page| &mut page.status, status),
            remigrate: Remigrate::Idle,
        }
    }
}

impl SystemPage {
    /// « Revérifier » : le serveur relit les versions publiées ; la carte suit sa réponse.
    fn recheck(&mut self, cx: &mut Context<Self>) {
        if self.checking {
            return;
        }
        self.checking = true;
        let client = tentacle_gpui_kit::engine::client(cx);
        cx.spawn(async move |page, cx| {
            let next = crate::overview::refresh_then_overview(client).await;
            let _ = page.update(cx, |page, cx| {
                page.checking = false;
                if let Ok(overview) = next {
                    page.overview.set(overview);
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
}

impl SystemPage {
    /// La migration depuis MariaDB, sous les faits ; « Migrer à nouveau » confirmé, puis envoyé.
    fn migration(&mut self, cx: &mut Context<Self>) -> Option<Div> {
        let raw = self
            .overview
            .get()
            .and_then(|overview| overview.database_migration.clone())?;
        let ask = cx.listener(|page: &mut SystemPage, _, _, cx| {
            page.remigrate = Remigrate::Asked;
            cx.notify();
        });
        let confirm = cx.listener(|page: &mut SystemPage, _, _, cx| page.remigrate(cx));
        crate::migration::panel(&raw, self.remigrate, Box::new(ask), Box::new(confirm))
    }

    /// `POST /api/admin/database/remigrate` : le serveur redémarre pour migrer à nouveau.
    fn remigrate(&mut self, cx: &mut Context<Self>) {
        if self.remigrate == Remigrate::Busy {
            return;
        }
        self.remigrate = Remigrate::Busy;
        let client = tentacle_gpui_kit::engine::client(cx);
        cx.spawn(async move |page, cx| {
            let intent = AdminIntent::Call {
                method: AdminCallMethod::Post,
                path: "/api/admin/database/remigrate".to_owned(),
                body: None,
            };
            let done = matches!(client.ask(intent).await, Ok(AdminAnswer::Call(_)));
            let _ = page.update(cx, |page, cx| {
                page.remigrate = if done { Remigrate::Done } else { Remigrate::Failed };
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// « Base de données » : la pastille à côté du titre, les faits, puis la migration.
    fn database(&mut self, cx: &mut Context<Self>) -> Div {
        let state = self.status.state();
        let database = state.clone();
        let database = match &database {
            Loadable::Ready(status) => status.get("database").filter(|d| d.is_object()),
            _ => None,
        };
        let title = t!("adminServices:databaseTitle");
        let description = crate::database::description(database);
        let Some(database) = database else {
            let failed = matches!(self.status.state(), Loadable::Failed(_)) || self.status.get().is_some();
            let content = if failed {
                section_error(cx.listener(|page: &mut SystemPage, _, _, cx| {
                    page.status.reload(cx, |page| &mut page.status, status);
                }))
            } else {
                div()
                    .flex()
                    .gap(px(16.0))
                    .child(skeleton(("db-wait", 0usize), px(240.0), px(40.0), theme::RADIUS_MD))
                    .child(skeleton(("db-wait", 1usize), px(240.0), px(40.0), theme::RADIUS_MD))
            };
            return pan::titled(title)
                .child(pan::hint(description).max_w(px(640.0)))
                .child(content.mt(px(16.0)));
        };
        let (tone, key) = crate::database::summary(database);
        let badge = kit::pill(tone, t!(&format!("adminServices:{key}")), true).into_any_element();
        pan::pan()
            .child(pan::pan_title(title, Some(badge)))
            .child(pan::hint(description).max_w(px(640.0)))
            .child(crate::database::facts(database).mt(px(18.0)))
            .children(self.migration(cx))
    }
}

/// Le corps d'une section que le serveur n'a pas rendue (`SectionError`).
fn section_error(retry: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static) -> Div {
    let p = theme::palette();
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(12.0))
        .rounded(px(14.0))
        .bg(p.status_error_bg)
        .px(px(16.0))
        .py(px(12.0))
        .child(
            div()
                .min_w_0()
                .flex_1()
                .text_size(px(14.0))
                .text_color(p.status_error_fg)
                .child(t!("adminServices:loadError")),
        )
        .child(
            Button::new("db-retry", t!("adminServices:retry"))
                .variant(ButtonVariant::Soft)
                .size(ButtonSize::Small)
                .on_click(retry),
        )
}

impl Render for SystemPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let header = Header::new(t!("adminServices:systemTitle")).description(t!("adminServices:systemDescription"));
        let mut body = kit::body();
        if let Some(overview) = self.overview.get() {
            let recheck = crate::overview::recheck_button(
                self.checking,
                cx.listener(|page: &mut SystemPage, _, _, cx| page.recheck(cx)),
            );
            let retry = crate::overview::retry_button(cx.listener(|page: &mut SystemPage, _, _, cx| page.recheck(cx)));
            body = body.child(crate::overview::server_card(overview, Some(recheck), Some(retry)));
        }
        body = body.child(self.database(cx));
        // REC-21 : la zone de danger, à part, sous la base.
        body = body.child(crate::danger::section());
        div()
            .children(bench::probe("admin.system"))
            .child(header.render(window))
            .child(body)
    }
}
