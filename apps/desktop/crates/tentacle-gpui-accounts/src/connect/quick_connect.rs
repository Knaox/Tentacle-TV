//! Quick Connect, EN TÊTE de la connexion directe (comme les clients officiels) : le moteur demande
//! un code (`session/quickConnectStart`) et dit la suite par évènement (`session/quickConnect` :
//! approuvé, expiré, échoué). L'écran quitté, le moteur cesse de demander.
use gpui::{Context, IntoElement, ParentElement, SharedString, Styled, Task, Window, div, px};
use tentacle_client::{QuickConnectState, SessionAnswer, SessionIntent};
use tentacle_gpui_kit::components::{Button, ButtonVariant, TitleSize, title};
use tentacle_gpui_kit::engine::{self, Refused};
use tentacle_gpui_kit::{activity, bench, t, theme};

use super::direct::DirectLogin;
use super::refusal::login_refusal_text;
use crate::auth::{AuthButton, AuthFrame, actions, form_width};

/// Ce que montre le bloc Quick Connect.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QcPhase {
    Asking,
    Code(String),
    Expired,
    Failed(SharedString),
    Approved,
}

impl DirectLogin {
    /// Demande un code (un par essai).
    pub(super) fn ask_code(&mut self, cx: &mut Context<Self>) {
        self.phase = QcPhase::Asking;
        cx.notify();
        let client = engine::client(cx);
        let base_url = self.base_url.clone();
        self.code_task = Some(cx.spawn(async move |view, cx| {
            let _flight = activity::track();
            let answer = client.ask(SessionIntent::QuickConnectStart { base_url }).await;
            let _ = view.update(cx, |view, cx| view.code_answered(answer, cx));
        }));
    }

    fn code_answered(&mut self, answer: Result<SessionAnswer, Refused>, cx: &mut Context<Self>) {
        self.phase = match answer {
            Ok(SessionAnswer::QuickConnectStart(code)) => QcPhase::Code(code.code),
            Ok(_) => QcPhase::Failed(t!("auth:quickConnectFailed").into()),
            Err(refused) => QcPhase::Failed(login_refusal_text(&refused.code).into()),
        };
        cx.notify();
    }

    /// La suite, dite par le moteur.
    pub(super) fn quick_connect_moved(&mut self, state: QuickConnectState, cx: &mut Context<Self>) {
        match state {
            QuickConnectState::Authorized => {
                self.phase = QcPhase::Approved;
                self.remember(cx);
            }
            QuickConnectState::Expired => self.phase = QcPhase::Expired,
            QuickConnectState::Failed => self.phase = QcPhase::Failed(t!("auth:quickConnectFailed").into()),
        }
        cx.notify();
    }

    /// L'écran du code : le code en très grand et où le taper, ou l'état ; puis le mot de passe.
    pub(super) fn quick_connect_screen(&self, window: &mut Window, cx: &mut Context<Self>) -> AuthFrame {
        let p = theme::palette();
        let note = |text: String| {
            div()
                .text_size(px(15.0))
                .line_height(px(22.0))
                .text_color(p.text_secondary)
                .child(text)
        };
        // La troisième (« Saisissez ce code ») est le titre de l'écran.
        let steps = ["auth:quickConnectStep1", "auth:quickConnectStep2"];
        let body = match &self.phase {
            QcPhase::Asking => note(t!("auth:connecting")),
            QcPhase::Code(code) => div()
                .flex()
                .flex_col()
                .gap(px(18.0))
                .child(
                    div()
                        .relative()
                        .children(bench::probe("auth.quick-connect.code"))
                        .child(
                            title(super::rapid_code::spaced(code), TitleSize::D0)
                                .max_width(form_width(window))
                                .color(p.accent),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .children(steps.into_iter().enumerate().map(|(index, key)| {
                            note(String::new())
                                .flex()
                                .child(div().w(px(22.0)).flex_none().child(format!("{}.", index + 1)))
                                .child(div().flex_1().min_w_0().child(t!(key)))
                        })),
                ),
            QcPhase::Expired => note(t!("auth:quickConnectExpired")),
            QcPhase::Failed(text) => note(text.to_string()).text_color(p.status_error_fg),
            QcPhase::Approved => note(t!("auth:signingIn")),
        };
        // Un échec se retente comme une expiration : un code neuf.
        let again = matches!(self.phase, QcPhase::Expired | QcPhase::Failed(_)).then(|| {
            AuthButton::new("auth.quick-connect.retry", t!("pairing:directNewCode"))
                .on_click(cx.listener(|view, _, _, cx| view.ask_code(cx)))
        });
        let password = Button::new("auth.use-password", t!("auth:usePasswordInstead"))
            .variant(ButtonVariant::Soft)
            .on_click(cx.listener(|view, _, window, cx| view.use_password(window, cx)));
        AuthFrame {
            key: "direct-code",
            title: t!("mue:enter.typeCode").into(),
            subtitle: None,
            header: None,
            body: body.into_any_element(),
            footer: Some(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(14.0))
                    .child(actions().children(again).child(password))
                    .child(self.footer(cx))
                    .into_any_element(),
            ),
        }
    }
}

/// La tâche qui annule la demande en cours (écran quitté, mot de passe choisi).
pub(super) fn cancel(cx: &mut gpui::App) -> Task<()> {
    let client = engine::client(cx);
    cx.spawn(async move |_| {
        let _ = client.ask(SessionIntent::QuickConnectCancel).await;
    })
}
