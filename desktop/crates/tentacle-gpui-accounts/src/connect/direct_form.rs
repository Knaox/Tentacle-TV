//! Le formulaire de la connexion directe (nom, mot de passe, comptes du serveur en puces) et le
//! pied de la carte (le serveur visé, « Changer de serveur »).
use gpui::{Context, IntoElement, ParentElement, Styled, div, prelude::*, px};
use tentacle_gpui_kit::{Icon, bench, icon, t, theme};

use super::Step;
use super::direct::DirectLogin;
use super::server_login::host_of;
use crate::auth::{AlertTone, AuthButton, AuthField, auth_alert, text_button};

impl DirectLogin {
    pub(super) fn password_form(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let p = theme::palette();
        let username = self.username.read(cx).value().to_string();
        let eye = self
            .password
            .eye("auth.toggle-password", |view: &mut Self| &mut view.password, cx);
        let users = self.public_users.get().filter(|users| !users.is_empty());
        let chips = users.map(|users| {
            div()
                .mb(px(16.0))
                .child(
                    div()
                        .mb(px(8.0))
                        .text_size(px(13.0))
                        .line_height(px(19.5))
                        .text_color(p.text_tertiary)
                        .child(t!("pairing:directPublicUsers")),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(8.0))
                        .children(users.iter().enumerate().map(|(index, user)| {
                            let name = user.clone();
                            // `.chip` : 24 de haut, rayon 6, `--fill-soft`, 12 / 600.
                            div()
                                .id(("auth-public-user", index))
                                .relative()
                                .children(bench::probe(format!("auth.public-user.{index}")))
                                .h(px(24.0))
                                .px(px(8.0))
                                .flex()
                                .items_center()
                                .rounded(theme::RADIUS_SM)
                                .bg(p.fill_soft)
                                .text_color(p.text_secondary)
                                .text_size(px(12.0))
                                .line_height(px(12.0))
                                .font_weight(theme::WEIGHT_SEMIBOLD)
                                .cursor_pointer()
                                .child(user.clone())
                                .on_click(cx.listener(move |view, _, window, cx| {
                                    let name = name.clone();
                                    view.username.update(cx, |state, cx| state.set_value(name, window, cx));
                                    view.password.state.update(cx, |state, cx| state.focus(window, cx));
                                }))
                        })),
                )
        });
        div().children(chips).child(
            div()
                .flex()
                .flex_col()
                .gap(px(16.0))
                .child(AuthField::new(&self.username, "username", t!("auth:username")).icon(Icon::User))
                .child(
                    AuthField::new(&self.password.state, "password", t!("auth:password"))
                        .icon(Icon::Lock)
                        .hint(t!("pairing:directPasswordOptional"))
                        .trailing(eye),
                )
                .children(self.error.clone().map(|error| auth_alert(AlertTone::Error, error)))
                .child(
                    AuthButton::new("auth.submit", t!("auth:signIn"))
                        .loading(self.busy, t!("auth:signingIn"))
                        .disabled(username.is_empty())
                        .on_click(cx.listener(|view, _, window, cx| view.submit(window, cx))),
                ),
        )
    }

    pub(super) fn footer(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let p = theme::palette();
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_center()
            .gap_x(px(8.0))
            .text_size(px(13.0))
            .line_height(px(19.5))
            .text_color(p.text_tertiary)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .min_w_0()
                    .child(icon(Icon::HardDrives, px(14.0), p.text_tertiary))
                    .child(
                        div()
                            .max_w(px(256.0))
                            .truncate()
                            .font_weight(theme::WEIGHT_MEDIUM)
                            .text_color(p.text_secondary)
                            .child(host_of(&self.base_url)),
                    ),
            )
            .child(text_button(
                "auth.change-server",
                t!("auth:changeServer"),
                None,
                cx.listener(|_, _, _, cx| cx.emit(Step::Choose)),
            ))
    }
}
