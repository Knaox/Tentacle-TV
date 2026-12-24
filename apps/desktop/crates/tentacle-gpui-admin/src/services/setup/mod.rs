//! « Réglages recommandés pour Jellyfin » (`SetupChecklist.tsx` + `SetupRows.tsx`, REC-46) : les
//! réglages qui rendent Tentacle complet, chacun avec l'état RÉEL du serveur connecté et son remède.
//! Lecture `/api/admin/jellyfin/setup`, geste `/api/admin/jellyfin/setup/apply` (un à la fois ; la
//! réponse porte l'état relu) — par `admin.call`. Ce qui reste à faire d'abord ; ce qui est en place
//! attend « Voir les N réglages déjà en place ». Une tâche lancée d'ici se suit (relu toutes les 5 s).
//! Jellyfin n'est jamais redémarré d'ici.
mod details;
mod model;
mod plugin_list;
mod row;
mod run;
mod run_view;
mod segments;

use std::time::Duration;

use gpui::{
    App, AppContext, Context, Div, Entity, FontWeight, InteractiveElement, IntoElement, ParentElement, Render,
    StatefulInteractiveElement, Styled, Task, Window, div, prelude::FluentBuilder, px,
};
use serde_json::{Value, json};
use tentacle_client::{AdminAnswer, AdminCallMethod, AdminIntent, Client, Refused};
use tentacle_gpui_kit::components::{skeleton, toast};
use tentacle_gpui_kit::engine::{Loadable, Resource};
use tentacle_gpui_kit::{Icon, engine, i18n, icon, t, theme};

use crate::kit::{self, Tone};
use model::{Report, apply_error_key, language_choice, needs_follow, settled};

const FOLLOW_EVERY: Duration = Duration::from_secs(5);

pub struct SetupSection {
    report: Resource<Report>,
    /// Le geste en vol (un seul à la fois, comme le serveur) et le dernier refusé.
    running: Option<String>,
    failed: Option<String>,
    show_settled: bool,
    _follow: Option<Task<()>>,
    /// « Installer / réparer » : la capacité `admin.segmentPlugins` (`None` : la page ne l'a pas dit).
    segment_plugins: Option<bool>,
    run: Option<run::Run>,
    run_starting: bool,
    run_failed: bool,
    learn_more: bool,
    _run_follow: Option<Task<()>>,
}

pub fn card(cx: &mut App) -> Entity<SetupSection> {
    cx.new(|cx| SetupSection {
        report: Resource::load(cx, |section: &mut SetupSection| &mut section.report, load),
        running: None,
        failed: None,
        show_settled: false,
        _follow: None,
        segment_plugins: None,
        run: None,
        run_starting: false,
        run_failed: false,
        learn_more: false,
        _run_follow: None,
    })
}

async fn call(client: &Client, method: AdminCallMethod, path: &str, body: Option<Value>) -> Result<Value, Refused> {
    let intent = AdminIntent::Call {
        method,
        path: path.to_owned(),
        body,
    };
    match client.ask(intent).await? {
        AdminAnswer::Call(value) => Ok(value),
        _ => Err(Refused::internal()),
    }
}

async fn load(client: Client) -> Result<Report, Refused> {
    let value = call(&client, AdminCallMethod::Get, "/api/admin/jellyfin/setup", None).await?;
    serde_json::from_value(value).map_err(|_| Refused::internal())
}

impl SetupSection {
    fn french(&self) -> bool {
        i18n::current_lang().code().starts_with("fr")
    }

    fn report(&self) -> Option<&Report> {
        self.report.get()
    }

    /// Un geste en un clic : la réponse porte l'état relu, posé tel quel.
    pub(super) fn apply(&mut self, action: String, cx: &mut Context<Self>) {
        if self.running.is_some() {
            return;
        }
        let mut body = json!({ "action": action });
        if action == "setMetadataLanguage" {
            let (language, country, _) = language_choice(self.french());
            body["language"] = json!(language);
            body["country"] = json!(country);
        }
        self.running = Some(action.clone());
        self.failed = None;
        let client = engine::client(cx);
        cx.spawn(async move |section, cx| {
            let answer = call(
                &client,
                AdminCallMethod::Post,
                "/api/admin/jellyfin/setup/apply",
                Some(body),
            )
            .await;
            let _ = section.update(cx, |section, cx| {
                section.running = None;
                let report = answer
                    .as_ref()
                    .ok()
                    .and_then(|value| value.get("report"))
                    .and_then(|report| serde_json::from_value::<Report>(report.clone()).ok());
                match (answer, report) {
                    (Ok(_), Some(report)) => {
                        section.report.set(report);
                        toast::show(cx, t!("adminJellyfin:applied"));
                    }
                    (answer, _) => {
                        section.failed = Some(action);
                        let code = answer.err().map(|refused| refused.code);
                        toast::failed(cx, t!(&format!("adminJellyfin:{}", apply_error_key(code.as_deref()))));
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// Tant qu'une tâche tourne (ou qu'une actualisation avance), la liste se relit.
    fn follow(&mut self, cx: &mut Context<Self>) {
        let wanted = self.report().is_some_and(needs_follow);
        if !wanted {
            self._follow = None;
            return;
        }
        if self._follow.is_some() {
            return;
        }
        self._follow = Some(cx.spawn(async move |section, cx| {
            cx.background_executor().timer(FOLLOW_EVERY).await;
            let _ = section.update(cx, |section, cx| {
                section._follow = None;
                section.report.reload(cx, |section| &mut section.report, load);
                cx.notify();
            });
        }));
    }

    fn rows(&self, report: &Report, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let mut list = div().flex().flex_col();
        let mut settled_rows = Vec::new();
        for (index, check) in report.checks.iter().enumerate() {
            if settled(check) {
                settled_rows.push((index, check));
                continue;
            }
            list = list.child(
                self.row(index, check, cx)
                    .when(index > 0, |row| row.border_t_1().border_color(p.border_subtle)),
            );
        }
        if !settled_rows.is_empty() {
            let open = self.show_settled;
            list = list.child(
                div()
                    .id("setup-show-settled")
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .py(px(10.0))
                    .border_t_1()
                    .border_color(p.border_subtle)
                    .text_size(px(14.0))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(p.accent)
                    .cursor_pointer()
                    .hover(|style| style.opacity(0.8))
                    .child(t!("adminJellyfin:setupShowSettled", count = settled_rows.len()))
                    .child(icon(
                        if open { Icon::CaretUp } else { Icon::CaretDown },
                        px(14.0),
                        p.accent,
                    ))
                    .on_click(cx.listener(|section, _, _, cx| {
                        section.show_settled = !section.show_settled;
                        cx.notify();
                    })),
            );
            if open {
                for (index, check) in settled_rows {
                    list = list.child(self.row(index, check, cx).border_t_1().border_color(p.border_subtle));
                }
            }
        }
        list
    }
}

impl Render for SetupSection {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.follow(cx);
        let (body, badge) = match self.report.state().clone() {
            Loadable::Ready(report) if report.error.is_none() => {
                let notice = report.restart_pending.then(|| {
                    let mut notice = kit::notice(
                        Tone::Warning,
                        Some(t!("adminJellyfin:restartPendingTitle")),
                        t!("adminJellyfin:restartPendingBody"),
                    );
                    if let Some(base) = report.dashboard_url.clone() {
                        notice = notice.child(
                            div()
                                .id("setup-open-dashboard")
                                .flex_none()
                                .text_size(px(14.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme::palette().text_primary)
                                .cursor_pointer()
                                .child(t!("adminJellyfin:openDashboard"))
                                .on_click(move |_, _, cx| cx.open_url(&format!("{base}/web/#/dashboard"))),
                        );
                    }
                    notice
                });
                (
                    div().children(notice).child(self.rows(&report, cx)),
                    self.progress_badge(&report),
                )
            }
            Loadable::Ready(report) => {
                let error = report.error.unwrap_or_default();
                let tone = if error == "not-configured" {
                    Tone::Info
                } else {
                    Tone::Error
                };
                // `INSTALLED_FAILURE_KEY` de la référence.
                let key = match error.as_str() {
                    "not-configured" => "installedNotConfigured",
                    "rejected" => "installedRejected",
                    "invalid" => "installedInvalid",
                    _ => "installedUnreachable",
                };
                (
                    div().child(kit::notice(tone, None, t!(&format!("adminJellyfin:{key}")))),
                    None,
                )
            }
            Loadable::Failed(_) => (
                div().child(kit::notice(Tone::Error, None, t!("adminJellyfin:loadError"))),
                None,
            ),
            _ => (
                div().flex().flex_col().gap(px(12.0)).children(
                    (0..3usize).map(|index| skeleton(("setup-wait", index), px(720.0), px(64.0), theme::RADIUS_MD)),
                ),
                None,
            ),
        };
        // Les réglages, puis la détection des passages, qui lit le même rapport.
        div()
            .flex()
            .flex_col()
            .gap(px(24.0))
            .child(crate::form::scoped_section(
                t!("adminJellyfin:setupTitle"),
                Some(t!("adminJellyfin:setupDescription")),
                badge.into_iter().collect(),
                body,
            ))
            .child(self.segments_panel(cx))
    }
}
