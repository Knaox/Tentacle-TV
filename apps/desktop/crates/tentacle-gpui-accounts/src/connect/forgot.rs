//! « Mot de passe oublié ? » (`ForgotPasswordPanel.tsx`), en vue de la carte de connexion : la
//! demande part par le moteur (`signup/passwordResetRequest`) ; envoyée, la carte le dit.
use gpui::{
    Context, Entity, EventEmitter, IntoElement, ParentElement, Render, SharedString, Styled, Subscription, Task,
    Window, div, prelude::*, px,
};
use tentacle_client::{AccountsIntent, SignupIntent};
use tentacle_gpui_kit::components::{InputEvent, InputState};
use tentacle_gpui_kit::engine;
use tentacle_gpui_kit::{Icon, activity, t, theme};

use super::Step;
use crate::auth::{AlertTone, AuthButton, AuthButtonKind, AuthField, AuthFrame, auth_alert, auth_layout, text_button};

pub struct ForgotPassword {
    server_url: Option<String>,
    username: Entity<InputState>,
    sending: bool,
    sent: bool,
    failed: Option<SharedString>,
    pending: Option<Task<()>>,
    _input: Subscription,
}

impl EventEmitter<Step> for ForgotPassword {}

impl ForgotPassword {
    pub fn new(server_url: Option<String>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let username = cx.new(|cx| InputState::new(window, cx).placeholder(t!("auth:usernamePlaceholder")));
        username.update(cx, |state, cx| state.focus(window, cx));
        let input = cx.subscribe(&username, |view, _, event: &InputEvent, cx| match event {
            InputEvent::PressEnter { .. } => view.submit(cx),
            InputEvent::Change => cx.notify(),
            _ => {}
        });
        Self {
            server_url,
            username,
            sending: false,
            sent: false,
            failed: None,
            pending: None,
            _input: input,
        }
    }

    fn name(&self, cx: &Context<Self>) -> String {
        self.username.read(cx).value().trim().to_owned()
    }

    fn submit(&mut self, cx: &mut Context<Self>) {
        let username = self.name(cx);
        if username.is_empty() || self.sending {
            return;
        }
        self.sending = true;
        self.failed = None;
        cx.notify();
        let client = engine::client(cx);
        let intent = SignupIntent::PasswordResetRequest {
            server_url: self.server_url.clone(),
            username,
        };
        self.pending = Some(cx.spawn(async move |view, cx| {
            let _flight = activity::track();
            let answer = client.ask(AccountsIntent::Signup(intent)).await;
            let _ = view.update(cx, |view, cx| {
                view.sending = false;
                match answer {
                    Ok(_) => view.sent = true,
                    Err(refused) if refused.code == "rate_limited" => {
                        view.failed = Some(t!("auth:registerRefusal.rate_limited").into());
                    }
                    Err(_) => view.failed = Some(t!("auth:requestFailed").into()),
                }
                cx.notify();
            });
        }));
    }

    fn back(&self) -> Step {
        Step::Server(self.server_url.clone())
    }
}

impl Render for ForgotPassword {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let body = if self.sent {
            div()
                .flex()
                .flex_col()
                .gap(px(20.0))
                .child(auth_alert(
                    AlertTone::Success,
                    div()
                        .child(
                            div()
                                .font_weight(theme::WEIGHT_SEMIBOLD)
                                .child(t!("auth:forgotPasswordSentTitle")),
                        )
                        .child(
                            div()
                                .mt(px(2.0))
                                .text_color(gpui::Rgba {
                                    a: 0.9,
                                    ..p.status_success_fg
                                })
                                .child(t!("auth:forgotPasswordSuccess")),
                        ),
                ))
                .child(
                    AuthButton::new("auth.back", t!("auth:backToSignIn"))
                        .kind(AuthButtonKind::Secondary)
                        .on_click(cx.listener(|view, _, _, cx| cx.emit(view.back()))),
                )
        } else {
            div()
                .flex()
                .flex_col()
                .gap(px(16.0))
                .child(AuthField::new(&self.username, "forgot-username", t!("auth:username")).icon(Icon::User))
                .children(self.failed.clone().map(|failed| auth_alert(AlertTone::Error, failed)))
                .child(
                    AuthButton::new("auth.submit", t!("auth:sendRequest"))
                        .loading(self.sending, t!("common:sending"))
                        .disabled(self.name(cx).is_empty())
                        .on_click(cx.listener(|view, _, _, cx| view.submit(cx))),
                )
                .child(div().flex().justify_center().child(text_button(
                    "auth.back",
                    t!("auth:backToSignIn"),
                    Some(Icon::ArrowLeft),
                    cx.listener(|view, _, _, cx| cx.emit(view.back())),
                )))
        };
        auth_layout(
            AuthFrame {
                // La même carte que la connexion : l'entrée ne rejoue pas.
                key: "server",
                title: t!("auth:forgotPasswordTitle").into(),
                subtitle: Some(t!("auth:forgotPasswordDescription").into()),
                header: None,
                body: body.into_any_element(),
                footer: None,
            },
            window,
            cx,
        )
    }
}
