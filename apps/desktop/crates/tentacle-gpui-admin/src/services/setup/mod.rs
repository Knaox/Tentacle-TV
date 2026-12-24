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

use std::collections::HashSet;
use std::time::Duration;

use gpui::{App, AppContext, Context, Div, Entity, IntoElement, ParentElement, Render, Styled, Task, Window, div, px};
use serde_json::{Value, json};
use tentacle_client::{AdminAnswer, AdminCallMethod, AdminIntent, Client, Refused};
use tentacle_gpui_kit::components::{Button, ButtonSize, skeleton, toast};
use tentacle_gpui_kit::engine::{Loadable, QueryKey, Resource};
use tentacle_gpui_kit::{engine, i18n, t, theme};

use crate::kit::{self, Tone};
use crate::pan;
use model::{Report, apply_error_key, language_choice, needs_follow, settled};

const FOLLOW_EVERY: Duration = Duration::from_secs(5);

pub struct SetupSection {
    report: Resource<Report>,
    /// Le geste en vol (un seul à la fois, comme le serveur) et le dernier refusé.
    running: Option<String>,
    failed: Option<String>,
    /// Les réglages en place dont le détail est ouvert.
    open: HashSet<String>,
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
        report: Resource::remembered(
            cx,
            QueryKey::new("admin.setup", &()),
            |section: &mut SetupSection| &mut section.report,
            load,
        ),
        running: None,
        failed: None,
        open: HashSet::new(),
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

    /// Ce qui reste à faire d'abord, puis ce qui est en place.
    fn rows(&self, report: &Report, cx: &mut Context<Self>) -> Div {
        let (done, left): (Vec<_>, Vec<_>) = report.checks.iter().enumerate().partition(|(_, check)| settled(check));
        pan::lines(
            left.into_iter()
                .chain(done)
                .map(|(index, check)| self.row(index, check, cx).into_any_element()),
        )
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
                            Button::new("setup-open-dashboard", t!("adminJellyfin:openDashboard"))
                                .size(ButtonSize::Small)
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
                    (0..3usize).map(|index| skeleton(("setup-wait", index), px(480.0), px(52.0), theme::RADIUS_MD)),
                ),
                None,
            ),
        };
        // Les réglages, puis la détection des passages, qui lit le même rapport.
        div()
            .flex()
            .flex_col()
            .gap(pan::BETWEEN)
            .child(crate::form::scoped_section(
                t!("adminJellyfin:setupTitle"),
                Some(t!("adminJellyfin:setupDescription")),
                badge.into_iter().collect(),
                body,
            ))
            .child(self.segments_panel(cx))
    }
}
