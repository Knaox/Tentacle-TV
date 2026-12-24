//! Admin › Système › « Zone de danger » (`DangerZoneSection.tsx`, REC-21) : la réinitialisation du
//! serveur, à part, bordée de rouge ; sa confirmation exige de TAPER le mot (« réinitialiser ») —
//! jamais deux clics. Le moteur vérifie le mot (`admin.resetServer`, refus `reset_unconfirmed`) ;
//! réussie, le serveur repart en installation : la session ne mène plus nulle part, on se déconnecte.
use gpui::{
    App, AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Window, div, prelude::FluentBuilder,
    px,
};
use tentacle_client::{AdminIntent, SessionIntent};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, Field, InputState, modal};
use tentacle_gpui_kit::theme::TextScaleExt as _;
use tentacle_gpui_kit::{Icon, engine, icon, route, t, theme};

use crate::pan;

/// La section, bordée de rouge, et son seul geste.
pub fn section() -> gpui::Div {
    let edge = gpui::Rgba {
        a: 0.5,
        ..theme::palette().status_error
    };
    pan::pan()
        // Le trait prend sur la marge.
        .border(px(1.5))
        .border_color(edge)
        .child(pan::pan_title(
            t!("adminServices:dangerTitle"),
            Some(crate::kit::server_scope().into_any_element()),
        ))
        .child(pan::hint(t!("adminServices:dangerDescription")))
        .child(pan::line(
            None,
            t!("adminServices:resetTitle"),
            Some(t!("adminServices:resetDescription").into()),
            Some(
                Button::new("system-reset", t!("adminServices:resetAction"))
                    .size(ButtonSize::Small)
                    .variant(ButtonVariant::Danger)
                    .icon(Icon::Warning)
                    .on_click(|_, _, cx| open(cx))
                    .into_any_element(),
            ),
        ))
}

struct ResetDialog {
    typed: Entity<InputState>,
    pending: bool,
    failed: bool,
}

fn open(cx: &mut App) {
    modal::open(cx, 480.0, |window, cx| {
        cx.new(|cx| ResetDialog {
            typed: cx.new(|cx| InputState::new(window, cx)),
            pending: false,
            failed: false,
        })
        .into()
    });
}

impl ResetDialog {
    fn confirm(&mut self, cx: &mut Context<Self>) {
        if self.pending {
            return;
        }
        let typed = self.typed.read(cx).value().to_string();
        let expected = t!("adminServices:resetConfirmWord");
        self.pending = true;
        self.failed = false;
        let client = engine::client(cx);
        cx.spawn(async move |dialog, cx| {
            let done = client.ask(AdminIntent::ResetServer { typed, expected }).await.is_ok();
            if done {
                let _ = client.ask(SessionIntent::Logout).await;
                cx.update(|cx| {
                    modal::close(cx);
                    route::navigate("/login", cx);
                });
                return;
            }
            let _ = dialog.update(cx, |dialog, cx| {
                dialog.pending = false;
                dialog.failed = true;
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
}

impl Render for ResetDialog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let word = t!("adminServices:resetConfirmWord");
        let typed = self.typed.read(cx).value().trim().to_lowercase();
        let confirmed = !typed.is_empty() && typed == word.to_lowercase();
        div()
            .p(px(24.0))
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(12.0))
                    .child(
                        div()
                            .size(px(40.0))
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .rounded(theme::RADIUS_LG)
                            .bg(p.status_error_bg)
                            .child(icon(Icon::Warning, px(20.0), p.status_error_fg)),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .child(
                                div()
                                    .text_scale(theme::title_at(theme::TitleSize::D3, px(1440.0)))
                                    .text_color(p.text_primary)
                                    .child(t!("adminServices:resetConfirmTitle")),
                            )
                            .child(
                                div()
                                    .mt(px(8.0))
                                    .text_size(px(14.0))
                                    .line_height(px(20.0))
                                    .text_color(p.text_tertiary)
                                    .child(t!("adminServices:resetConfirmBody")),
                            ),
                    ),
            )
            .child(
                div()
                    .mt(px(20.0))
                    .mb(px(8.0))
                    .text_size(px(14.0))
                    .text_color(p.text_secondary)
                    .child(t!("adminServices:resetConfirmPrompt", word = word.clone())),
            )
            .child(Field::new(&self.typed))
            .when(self.failed, |dialog| {
                dialog.child(
                    div()
                        .mt(px(12.0))
                        .text_size(px(14.0))
                        .text_color(p.status_error_fg)
                        .child(t!("adminServices:resetFailed", message = String::new())),
                )
            })
            .child(
                div()
                    .mt(px(24.0))
                    .flex()
                    .flex_wrap()
                    .justify_end()
                    .gap(px(8.0))
                    .child(
                        Button::new("reset-cancel", t!("adminServices:cancel"))
                            .variant(ButtonVariant::Soft)
                            .disabled(self.pending)
                            .on_click(|_, _, cx| modal::close(cx)),
                    )
                    .child(
                        Button::new(
                            "reset-confirm",
                            if self.pending {
                                t!("adminServices:resetting")
                            } else {
                                t!("adminServices:resetConfirm")
                            },
                        )
                        .variant(ButtonVariant::Danger)
                        .disabled(!confirmed || self.pending)
                        .on_click(cx.listener(|dialog, _, _, cx| dialog.confirm(cx))),
                    ),
            )
    }
}
