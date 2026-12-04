//! La connexion DIRECTE à un Jellyfin (le bureau sans serveur Tentacle) : Quick Connect en tête
//! s'il est ouvert (`connect/quickConnectEnabled`), sinon — ou sur demande — le nom et le mot de
//! passe, les comptes que le serveur montre en puces (`connect/publicUsers`). Après la connexion,
//! l'appareil retient le compte (`accounts/directRemember`) : « Qui regarde ? » le connaîtra.
//!
//! La référence CEF n'a pas cet écran : c'est celui de la connexion, au même habillage.
use gpui::{
    Context, Entity, EventEmitter, IntoElement, Render, SharedString, Styled, Subscription, Task, Window, div,
    prelude::*, px,
};
use tentacle_client::{
    AccountsIntent, Client, ConnectAnswer, ConnectIntent, DirectAccountsIntent, Event, SessionAnswer, SessionEvent,
    SessionIntent, SessionView,
};
use tentacle_gpui_kit::components::{InputEvent, InputState};
use tentacle_gpui_kit::engine::{self, Refused, Resource};
use tentacle_gpui_kit::{activity, session, t};

use super::Step;
use super::quick_connect::{self, QcPhase};
use super::refusal::login_refusal_text;
use crate::auth::{AuthFrame, Secret, auth_layout};

pub struct DirectLogin {
    pub(super) base_url: String,
    pub(super) username: Entity<InputState>,
    pub(super) password: Secret,
    pub(super) busy: bool,
    /// La session rendue par la connexion, le temps de retenir le compte.
    signed_in: Option<SessionView>,
    /// Le formulaire a reçu le focus à sa première apparition.
    focused: bool,
    pub(super) error: Option<SharedString>,
    /// Faux tant qu'on ne sait pas, ou si le serveur l'a fermé.
    quick_connect: Resource<bool>,
    /// Les noms des comptes que le serveur montre sur son écran de connexion.
    pub(super) public_users: Resource<Vec<String>>,
    with_password: bool,
    pub(super) phase: QcPhase,
    pub(super) code_task: Option<Task<()>>,
    pending: Option<Task<()>>,
    /// Le réveil de la fenêtre quand on sait si Quick Connect est ouvert (`wake.rs`).
    _wake: Task<()>,
    _subscriptions: Vec<Subscription>,
}

impl EventEmitter<Step> for DirectLogin {}

async fn quick_connect_enabled(client: Client, base_url: String) -> Result<bool, Refused> {
    let answer = client.ask(ConnectIntent::QuickConnectEnabled { base_url }).await;
    Ok(matches!(answer, Ok(ConnectAnswer::QuickConnectEnabled(true))))
}

async fn public_users(client: Client, base_url: String) -> Result<Vec<String>, Refused> {
    match client.ask(ConnectIntent::PublicUsers { base_url }).await {
        Ok(ConnectAnswer::PublicUsers(users)) => Ok(users.into_iter().map(|user| user.name).collect()),
        _ => Ok(Vec::new()),
    }
}

fn on_input(view: &mut DirectLogin, event: &InputEvent, window: &mut Window, cx: &mut Context<DirectLogin>) {
    match event {
        InputEvent::PressEnter { .. } => view.submit(window, cx),
        InputEvent::Change => cx.notify(),
        _ => {}
    }
}

impl DirectLogin {
    pub fn new(base_url: String, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let username = cx.new(|cx| InputState::new(window, cx).placeholder(t!("auth:jellyfinUsernamePlaceholder")));
        let password = Secret::with_placeholder(t!("auth:jellyfinPasswordPlaceholder"), window, cx);
        let (for_quick, for_users) = (base_url.clone(), base_url.clone());
        let subscriptions = vec![
            cx.subscribe_in(&username, window, |view, _, event: &InputEvent, window, cx| {
                on_input(view, event, window, cx);
            }),
            cx.subscribe_in(&password.state, window, |view, _, event: &InputEvent, window, cx| {
                on_input(view, event, window, cx);
            }),
            engine::on_event(cx, |view, event, cx| {
                if let Event::Session(SessionEvent::QuickConnect { state }) = event {
                    view.quick_connect_moved(*state, cx);
                }
            }),
            // L'écran quitté : le moteur cesse d'interroger le serveur.
            cx.on_release(|_, cx| quick_connect::cancel(cx).detach()),
        ];
        Self {
            base_url,
            username,
            password,
            busy: false,
            signed_in: None,
            focused: false,
            error: None,
            quick_connect: Resource::load(
                cx,
                |view: &mut Self| &mut view.quick_connect,
                move |client| quick_connect_enabled(client, for_quick),
            ),
            public_users: Resource::load(
                cx,
                |view: &mut Self| &mut view.public_users,
                move |client| public_users(client, for_users),
            ),
            with_password: false,
            phase: QcPhase::Asking,
            code_task: None,
            pending: None,
            _wake: crate::wake::wake_when(cx, |view: &Self| !view.quick_connect.is_loading()),
            _subscriptions: subscriptions,
        }
    }

    /// Quick Connect se montre : ouvert sur ce serveur, et le mot de passe pas demandé.
    fn shows_quick_connect(&self) -> bool {
        !self.with_password && self.quick_connect.get().copied() == Some(true)
    }

    pub(super) fn use_password(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.with_password = true;
        self.code_task = None;
        quick_connect::cancel(cx).detach();
        let _ = window;
        cx.notify();
    }

    pub(super) fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let username = self.username.read(cx).value().to_string();
        if self.busy || username.is_empty() {
            return;
        }
        self.busy = true;
        self.error = None;
        cx.notify();
        let client = engine::client(cx);
        let intent = SessionIntent::LoginDirect {
            base_url: self.base_url.clone(),
            username,
            password: self.password.value(cx),
        };
        self.pending = Some(cx.spawn_in(window, async move |view, cx| {
            let _flight = activity::track();
            let answer = client.ask(intent).await;
            let _ = view.update_in(cx, |view, window, cx| view.answered(answer, window, cx));
        }));
    }

    fn answered(&mut self, answer: Result<SessionAnswer, Refused>, window: &mut Window, cx: &mut Context<Self>) {
        match answer {
            Ok(SessionAnswer::LoginDirect(view)) => {
                self.signed_in = Some(view);
                self.remember(cx);
            }
            Ok(_) => {
                self.busy = false;
                self.error = Some(t!("auth:loginFailed").into());
            }
            Err(refused) => {
                self.busy = false;
                self.error = Some(login_refusal_text(&refused.code).into());
                if refused.code == "invalid_credentials" {
                    self.password.state.update(cx, |state, cx| {
                        state.focus(window, cx);
                        state.select_all(window, cx);
                    });
                }
            }
        }
        cx.notify();
    }

    /// Après une connexion réussie : l'appareil retient le compte, puis la session s'ouvre (la
    /// garde des routes mène à l'accueil).
    pub(super) fn remember(&mut self, cx: &mut Context<Self>) {
        let client = engine::client(cx);
        let known = self.signed_in.take();
        self.pending = Some(cx.spawn(async move |_, cx| {
            let _flight = activity::track();
            let remember = DirectAccountsIntent::DirectRemember {
                server_name: None,
                server_version: None,
            };
            let _ = client.ask(AccountsIntent::Direct(remember)).await;
            let session = match known {
                Some(view) => Some(view),
                None => match client.ask(SessionIntent::Current).await {
                    Ok(SessionAnswer::Current(view)) => view,
                    _ => None,
                },
            };
            if session.is_some() {
                // Une session ouverte ICI, en direct : s'y connecter, c'est déjà choisir son compte
                // (la garde des routes le sait : `profiles::launch::track`).
                cx.update(|cx| session::set_status(session, cx));
            }
        }));
    }
}

impl Render for DirectLogin {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let quick = self.shows_quick_connect();
        // Le premier code se demande quand on SAIT Quick Connect ouvert.
        if quick && self.code_task.is_none() && self.phase == QcPhase::Asking {
            self.ask_code(cx);
        }
        let body = if quick {
            self.quick_connect_block(window, cx).into_any_element()
        } else if self.quick_connect.is_loading() && !self.with_password {
            // Tant qu'on ne sait pas : rien ne clignote entre le code et le formulaire.
            div().h(px(180.0)).into_any_element()
        } else {
            if !self.focused {
                self.focused = true;
                self.username.update(cx, |state, cx| state.focus(window, cx));
            }
            self.password_form(cx).into_any_element()
        };
        let footer = self.footer(cx);
        auth_layout(
            AuthFrame {
                key: "direct",
                title: t!("pairing:directSignInTitle").into(),
                subtitle: Some(t!("auth:directSignInSubtitle").into()),
                header: None,
                body,
                footer: Some(footer.into_any_element()),
            },
            window,
            cx,
        )
    }
}
