//! Le formulaire de la connexion directe (nom, mot de passe, comptes du serveur en pastilles) et le
//! serveur visé, « Changer de serveur ».
use gpui::{AnyElement, Context, Div, IntoElement, ParentElement, Styled, div, px};
use tentacle_gpui_kit::components::Chip;
use tentacle_gpui_kit::{t, theme};

use super::Step;
use super::direct::DirectLogin;
use super::server_login::server_line;
use crate::auth::{AlertTone, AuthButton, AuthField, actions, auth_alert};

impl DirectLogin {
    /// Les comptes que le serveur montre : en choisir un écrit son nom et mène au mot de passe.
    fn public_accounts(&self, cx: &mut Context<Self>) -> Option<Div> {
        let users = self.public_users.get().filter(|users| !users.is_empty())?;
        let chips = users.iter().enumerate().map(|(index, user)| {
            let name = user.clone();
            Chip::new(("auth.public-user", index), user.clone()).on_click(cx.listener(move |view, _, window, cx| {
                let name = name.clone();
                view.username.update(cx, |state, cx| state.set_value(name, window, cx));
                view.password.state.update(cx, |state, cx| state.focus(window, cx));
            }))
        });
        Some(
            div()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(
                    div()
                        .text_size(px(14.0))
                        .line_height(px(20.0))
                        .text_color(theme::palette().text_tertiary)
                        .child(t!("pairing:directPublicUsers")),
                )
                .child(div().flex().flex_wrap().gap(px(8.0)).children(chips)),
        )
    }

    pub(super) fn password_form(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let username = self.username.read(cx).value().to_string();
        let eye = self
            .password
            .eye("auth.toggle-password", |view: &mut Self| &mut view.password, cx);
        div()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .children(self.public_accounts(cx))
            .child(AuthField::new(&self.username, "username", t!("auth:username")))
            .child(
                AuthField::new(&self.password.state, "password", t!("auth:password"))
                    .hint(t!("pairing:directPasswordOptional"))
                    .trailing(eye),
            )
            .children(self.error.clone().map(|error| auth_alert(AlertTone::Error, error)))
            .child(
                actions().child(
                    AuthButton::new("auth.submit", t!("auth:signIn"))
                        .loading(self.busy, t!("auth:signingIn"))
                        .disabled(username.is_empty())
                        .on_click(cx.listener(|view, _, window, cx| view.submit(window, cx))),
                ),
            )
    }

    pub(super) fn footer(&self, cx: &mut Context<Self>) -> AnyElement {
        server_line(
            Some(tentacle_client::server_address_label(&self.base_url)),
            cx.listener(|_, _, _, cx| cx.emit(Step::Choose)),
        )
        .into_any_element()
    }
}
