//! Admin › Sessions en direct (`AdminSessions.tsx`) : tout ce qui se lit sur le serveur, relu toutes
//! les 3 s, la barre qui avance à la seconde ; la main pour intervenir, chaque commande suivie jusqu'à
//! ce que l'instantané en montre l'effet. L'instantané habillé et les gestes viennent du moteur
//! (`admin.sessionsPage`, `admin.sessionAction`).
mod actions;
mod card;
mod compose;
mod details;
mod group;
mod messaging;
pub(crate) mod pills;
mod preview;

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use gpui::{
    AnyView, App, AppContext, Context, FontWeight, IntoElement, ParentElement, Render, Styled, Task, Window, div, px,
};
use tentacle_client::{AdminAnswer, AdminFeedback, AdminIntent, AdminSessionsPage, Client, Refused};
use tentacle_gpui_kit::{Icon, bench, engine, i18n, icon, t, theme};

use crate::kit::{self, Header, Tone};

const REFRESH: Duration = Duration::from_secs(3);

pub struct SessionsPage {
    page: Option<AdminSessionsPage>,
    failed: bool,
    pub(crate) now: f64,
    feedback: Vec<(String, AdminFeedback)>,
    /// La rédaction ouverte, qui attend la réponse de son envoi.
    composer: Option<gpui::WeakEntity<compose::Composer>>,
    _poll: Task<()>,
}

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(SessionsPage::new).into()
}

pub(super) fn now_ms() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |since| since.as_secs_f64() * 1000.0)
}

async fn snapshot(client: Client) -> Result<AdminSessionsPage, Refused> {
    let locale = i18n::current_lang().code().to_owned();
    match client.ask(AdminIntent::SessionsPage { locale }).await? {
        AdminAnswer::SessionsPage(page) => Ok(*page),
        _ => Err(Refused::internal()),
    }
}

impl SessionsPage {
    fn new(cx: &mut Context<Self>) -> Self {
        // Une boucle : l'instantané toutes les 3 s, la barre à la seconde entre deux.
        let poll = cx.spawn(async move |page, cx| {
            let mut tick = 0_u32;
            loop {
                if tick.is_multiple_of(3) {
                    let client = cx.update(|cx| engine::client(cx));
                    let answer = snapshot(client).await;
                    if page.update(cx, |page, cx| page.take(answer, cx)).is_err() {
                        break;
                    }
                } else if page.update(cx, |page, cx| page.tick(cx)).is_err() {
                    break;
                }
                tick = tick.wrapping_add(1);
                cx.background_executor().timer(REFRESH / 3).await;
            }
        });
        Self {
            page: None,
            failed: false,
            now: now_ms(),
            feedback: Vec::new(),
            composer: None,
            _poll: poll,
        }
    }

    fn take(&mut self, answer: Result<AdminSessionsPage, Refused>, cx: &mut Context<Self>) {
        match answer {
            Ok(page) => {
                self.page = Some(page);
                self.failed = false;
            }
            Err(_) => self.failed = self.page.is_none(),
        }
        self.now = now_ms();
        self.settle(cx);
        cx.notify();
    }

    /// La barre avance (une lecture en cours, une commande suivie) ; au repos, rien ne se redessine.
    fn tick(&mut self, cx: &mut Context<Self>) {
        let moving = self.page.as_ref().is_some_and(|page| {
            page.playing.iter().any(|card| !card.is_paused) || page.groups.iter().any(|group| !group.is_paused)
        });
        if moving || !self.feedback.is_empty() {
            self.now = now_ms();
            self.settle(cx);
            cx.notify();
        }
    }

    pub(crate) fn clock_offset(&self) -> f64 {
        self.page.as_ref().map_or(0.0, |page| page.clock_offset_ms)
    }

    pub(crate) fn feedback_of(&self, id: &str) -> Option<AdminFeedback> {
        self.feedback
            .iter()
            .find(|(known, _)| known == id)
            .map(|(_, feedback)| *feedback)
    }
}

fn section_title(title: String) -> gpui::Div {
    div()
        .mb(px(12.0))
        .text_size(px(16.0))
        .line_height(px(24.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme::palette().text_primary)
        .child(title)
}

fn grid(cards: Vec<gpui::Div>) -> gpui::Div {
    let mut rows = div().flex().flex_col().gap(px(16.0));
    let mut cards = cards.into_iter();
    while let Some(first) = cards.next() {
        let second = cards.next();
        rows = rows.child(
            div()
                .flex()
                .items_start()
                .gap(px(16.0))
                .child(first.flex_1().min_w_0())
                .child(second.map_or_else(|| div().flex_1(), |card| card.flex_1().min_w_0())),
        );
    }
    rows
}

impl Render for SessionsPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let mut header = Header::new(t!("sessions:title"))
            .badge(kit::pill(Tone::Success, t!("sessions:live"), false))
            .description(t!("sessions:description"));
        let mut body = kit::body();
        match self.page.clone() {
            None if self.failed => {
                body = body.child(kit::notice(Tone::Error, None, t!("sessions:loadError")));
            }
            None => {
                body = body.child(grid(vec![
                    tentacle_gpui_kit::components::panel().h(px(192.0)),
                    tentacle_gpui_kit::components::panel().h(px(192.0)),
                ]));
            }
            Some(page) => {
                header = header.summary(details::summary(&page.counts));
                if page.playing.is_empty() && page.groups.is_empty() {
                    body = body.child(
                        tentacle_gpui_kit::components::panel()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap(px(12.0))
                            .px(px(24.0))
                            .py(px(48.0))
                            .child(icon(Icon::MonitorPlay, px(32.0), p.text_quaternary))
                            .child(
                                div()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(p.text_primary)
                                    .child(t!("sessions:empty")),
                            )
                            .child(
                                div()
                                    .text_size(px(14.0))
                                    .text_color(p.text_tertiary)
                                    .child(t!("sessions:emptyHint")),
                            ),
                    );
                }
                if !page.playing.is_empty() {
                    let cards = page
                        .playing
                        .iter()
                        .map(|item| card::session_card(item, self, cx))
                        .collect();
                    body = body.child(
                        div()
                            .child(section_title(t!("sessions:sectionPlaying")))
                            .child(grid(cards)),
                    );
                }
                if !page.groups.is_empty() {
                    let cards = page
                        .groups
                        .iter()
                        .map(|group| group::group_card(group, self, cx))
                        .collect();
                    body = body.child(
                        div()
                            .child(section_title(t!("sessions:sectionGroups")))
                            .child(grid(cards)),
                    );
                }
                if !page.idle.is_empty() {
                    body = body.child(
                        div()
                            .child(section_title(t!("sessions:sectionIdle")))
                            .child(group::idle_list(&page.idle, self, cx)),
                    );
                }
            }
        }
        div()
            .children(bench::probe("admin.sessions"))
            .child(header.render())
            .child(body)
    }
}
