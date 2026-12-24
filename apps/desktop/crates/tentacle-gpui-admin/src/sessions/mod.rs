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
mod recipient;

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use gpui::{
    AnyElement, AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Task, Window, div, px,
};
use tentacle_client::{AdminAnswer, AdminFeedback, AdminIntent, AdminSessionsPage, Client, Refused};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant};
use tentacle_gpui_kit::{Icon, bench, engine, i18n, route, t};

use crate::kit::{self, Header, Tone};
use crate::overview::Watching;
use crate::pan;
use crate::screen::narrow;

/// L'instantané, toutes les 3 s sur la page, toutes les 10 s à l'accueil ; entre deux, la barre avance.
const SECOND: Duration = Duration::from_secs(1);
const PAGE_EVERY: u32 = 3;
const GLIMPSE_EVERY: u32 = 10;

pub struct SessionsPage {
    page: Option<AdminSessionsPage>,
    failed: bool,
    pub(crate) now: f64,
    feedback: Vec<(String, AdminFeedback)>,
    /// La rédaction ouverte, qui attend la réponse de son envoi.
    composer: Option<gpui::WeakEntity<compose::Composer>>,
    /// « En ce moment », à l'accueil : les lectures seules, sans en-tête.
    glimpse: bool,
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

fn snapshot_key() -> engine::QueryKey {
    engine::QueryKey::new("admin.sessions", &i18n::current_lang().code())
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
        Self::every(PAGE_EVERY, cx)
    }

    /// Les lectures en cours, pour l'accueil de l'administration.
    pub(crate) fn glimpse(cx: &mut Context<Self>) -> Self {
        Self {
            glimpse: true,
            ..Self::every(GLIMPSE_EVERY, cx)
        }
    }

    /// Combien regardent ; `None` tant que rien n'est lu.
    pub(crate) fn watching(&self) -> Option<Watching> {
        self.page.as_ref().map(|page| Watching {
            playing: page.playing.len() as u32,
            paused: page.playing.iter().filter(|card| card.is_paused).count() as u32,
            groups: page.groups.len() as u32,
        })
    }

    fn every(period: u32, cx: &mut Context<Self>) -> Self {
        // Une boucle : l'instantané à sa période, la barre à la seconde entre deux.
        let poll = cx.spawn(async move |page, cx| {
            let mut tick = 0_u32;
            loop {
                if tick.is_multiple_of(period) {
                    let client = cx.update(|cx| engine::client(cx));
                    let answer = snapshot(client).await;
                    if page.update(cx, |page, cx| page.take(answer, cx)).is_err() {
                        break;
                    }
                } else if page.update(cx, |page, cx| page.tick(cx)).is_err() {
                    break;
                }
                tick = tick.wrapping_add(1);
                cx.background_executor().timer(SECOND).await;
            }
        });
        Self {
            // L'instantané de la visite d'avant, le temps du premier.
            page: engine::recall(&snapshot_key()),
            failed: false,
            now: now_ms(),
            feedback: Vec::new(),
            composer: None,
            glimpse: false,
            _poll: poll,
        }
    }

    fn take(&mut self, answer: Result<AdminSessionsPage, Refused>, cx: &mut Context<Self>) {
        match answer {
            Ok(page) => {
                engine::keep(&snapshot_key(), page.clone());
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

/// Une section : son titre, ce qui le suit, ses lignes.
fn section(title: String, trailing: Option<AnyElement>, rows: Vec<AnyElement>) -> gpui::Div {
    pan::pan()
        .pb(px(10.0))
        .child(pan::pan_title(title, trailing))
        .child(pan::lines(rows))
}

impl SessionsPage {
    fn playing(&self, page: &AdminSessionsPage, window: &Window, cx: &mut Context<Self>) -> Option<gpui::Div> {
        if page.playing.is_empty() {
            return None;
        }
        let narrow = narrow(window);
        let rows = page
            .playing
            .iter()
            .map(|item| card::row(item, narrow, self.glimpse, self, cx))
            .collect();
        Some(if self.glimpse {
            let all = Button::new("sessions-all", t!("mueAdmin:overview.allSessions"))
                .size(ButtonSize::Small)
                .variant(ButtonVariant::Ghost)
                .on_click(|_, _, cx| route::navigate("/admin/sessions", cx));
            section(t!("mueAdmin:overview.now"), Some(all.into_any_element()), rows)
        } else {
            let counts = details::summary(&page.counts).into_any_element();
            section(t!("sessions:sectionPlaying"), Some(counts), rows)
        })
    }

    fn sections(&self, page: &AdminSessionsPage, window: &Window, cx: &mut Context<Self>) -> gpui::Div {
        let mut body = kit::body().children(self.playing(page, window, cx));
        if page.playing.is_empty() && page.groups.is_empty() {
            body = body.child(pan::pan().child(crate::empty::empty_with_icon(
                Icon::MonitorPlay,
                t!("sessions:empty"),
                t!("sessions:emptyHint"),
                None,
            )));
        }
        if !page.groups.is_empty() {
            let rows = page
                .groups
                .iter()
                .map(|group| group::group_row(group, self, cx).into_any_element())
                .collect();
            body = body.child(section(t!("sessions:sectionGroups"), None, rows));
        }
        if !page.idle.is_empty() {
            let rows = page
                .idle
                .iter()
                .map(|session| group::idle_row(session, self, cx).into_any_element())
                .collect();
            body = body.child(section(t!("sessions:sectionIdle"), None, rows));
        }
        body
    }
}

impl Render for SessionsPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page = self.page.clone();
        if self.glimpse {
            return div().children(page.and_then(|page| self.playing(&page, window, cx)));
        }
        let header = Header::new(t!("sessions:title"))
            .badge(kit::pill(Tone::Success, t!("sessions:live"), false))
            .description(t!("sessions:description"));
        let body = match page {
            None if self.failed => kit::notice(Tone::Error, None, t!("sessions:loadError")),
            None => pan::pan().h(px(220.0)),
            Some(page) => self.sections(&page, window, cx),
        };
        div()
            .relative()
            .children(bench::probe("admin.sessions"))
            .child(header.render(window))
            .child(body)
    }
}
