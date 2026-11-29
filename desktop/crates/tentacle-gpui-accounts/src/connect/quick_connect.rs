//! Quick Connect, EN TÊTE de la connexion directe (comme les clients officiels) : le moteur demande
//! un code (`session/quickConnectStart`) et dit la suite par évènement (`session/quickConnect` :
//! approuvé, expiré, échoué). L'écran quitté, le moteur cesse de demander.
use gpui::{Context, IntoElement, ParentElement, SharedString, Styled, Task, Window, div, px};
use tentacle_client::{QuickConnectState, SessionAnswer, SessionIntent};
use tentacle_gpui_kit::engine::{self, Refused};
use tentacle_gpui_kit::theme::{self, TextScale};
use tentacle_gpui_kit::{activity, bench, t};

use super::direct::DirectLogin;
use super::refusal::login_refusal_text;
use crate::auth::{AuthButton, AuthButtonKind, text_button};
use crate::text::tracked;

/// Ce que montre le bloc Quick Connect.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QcPhase {
    Asking,
    Code(String),
    Expired,
    Failed(SharedString),
    Approved,
}

/// Le code : `font-display text-display-2 tracking-[0.3em]`, centré.
const CODE: TextScale = theme::DISPLAY_2;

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

    /// Le bloc : les trois étapes et le code, ou l'état, puis « Utiliser un mot de passe ».
    pub(super) fn quick_connect_block(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let p = theme::palette();
        let small = |text: String| {
            div()
                .text_size(px(14.0))
                .line_height(px(20.0))
                .text_color(p.text_secondary)
                .child(text)
        };
        let mut block = div().flex().flex_col().gap(px(16.0));
        block = match &self.phase {
            QcPhase::Asking => block.child(small(t!("auth:connecting")).text_color(p.text_tertiary)),
            QcPhase::Code(code) => block
                .child(
                    div().flex().flex_col().gap(px(8.0)).children(
                        [
                            "auth:quickConnectStep1",
                            "auth:quickConnectStep2",
                            "auth:quickConnectStep3",
                        ]
                        .into_iter()
                        .enumerate()
                        .map(|(index, key)| {
                            // `list-decimal pl-5` : le numéro dans la marge de 20.
                            div()
                                .flex()
                                .text_size(px(14.0))
                                .line_height(px(20.0))
                                .text_color(p.text_secondary)
                                .child(div().w(px(20.0)).flex_none().child(format!("{}.", index + 1)))
                                .child(div().flex_1().min_w_0().child(t!(key)))
                        }),
                    ),
                )
                .child(
                    div()
                        .relative()
                        .children(bench::probe("auth.quick-connect.code"))
                        .flex()
                        .justify_center()
                        // L'interlettrage suit AUSSI le dernier caractère : le code se décale d'autant.
                        .child(tracked(
                            code.clone().into(),
                            CODE,
                            CODE.size * 0.3,
                            p.text_primary,
                            window,
                        )),
                ),
            QcPhase::Expired => block.child(small(t!("auth:quickConnectExpired"))).child(
                AuthButton::new("auth.quick-connect.retry", t!("pairing:directNewCode"))
                    .kind(AuthButtonKind::Secondary)
                    .on_click(cx.listener(|view, _, _, cx| view.ask_code(cx))),
            ),
            QcPhase::Failed(text) => block.child(small(text.to_string()).text_color(p.status_error_fg)),
            QcPhase::Approved => block.child(small(t!("auth:signingIn"))),
        };
        block.child(div().flex().justify_center().child(text_button(
            "auth.use-password",
            t!("auth:usePasswordInstead"),
            None,
            cx.listener(|view, _, window, cx| view.use_password(window, cx)),
        )))
    }
}

/// La tâche qui annule la demande en cours (écran quitté, mot de passe choisi).
pub(super) fn cancel(cx: &mut gpui::App) -> Task<()> {
    let client = engine::client(cx);
    cx.spawn(async move |_| {
        let _ = client.ask(SessionIntent::QuickConnectCancel).await;
    })
}
