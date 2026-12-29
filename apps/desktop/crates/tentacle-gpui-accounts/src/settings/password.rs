//! Compte et sécurité › « Mot de passe » (`ChangePasswordSection.tsx`, intégré) : l'actuel, le
//! nouveau (6 caractères au moins), sa confirmation ; « Enregistrer » ; le refus ou « Mot de passe
//! modifié » dessous. Le compte Jellyfin change par le moteur (`accounts/accountAction` ›
//! `changePassword`) ; rien n'est gardé ici, les champs se vident après.
use gpui::{AppContext, Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, px};
use tentacle_client::{AccountActionIntent, AccountsIntent, PASSWORD_MIN};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, IconButton};
use tentacle_gpui_kit::{Icon, engine, t, theme};

use crate::auth::{AuthField, Secret};

pub struct PasswordForm {
    current: Secret,
    next: Secret,
    confirm: Secret,
    said: Option<(SharedString, bool)>,
    pending: bool,
    /// L'œil du premier champ démasque les TROIS (`show`).
    show: bool,
}

impl PasswordForm {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            current: Secret::new(window, cx),
            next: Secret::new(window, cx),
            confirm: Secret::new(window, cx),
            said: None,
            pending: false,
            show: false,
        }
    }

    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (current, next, confirm) = (self.current.value(cx), self.next.value(cx), self.confirm.value(cx));
        let refusal = if next.chars().count() < PASSWORD_MIN as usize {
            Some(t!("preferences:passwordTooShort"))
        } else if next != confirm {
            Some(t!("preferences:passwordMismatch"))
        } else {
            None
        };
        if let Some(refusal) = refusal {
            self.said = Some((refusal.into(), false));
            cx.notify();
            return;
        }
        self.pending = true;
        self.said = None;
        cx.notify();
        let client = engine::client(cx);
        let handle = window.window_handle();
        cx.spawn(async move |form, cx| {
            let done = client
                .ask(AccountsIntent::Action(AccountActionIntent::ChangePassword {
                    current,
                    next,
                }))
                .await;
            let _ = cx.update_window(handle, |_, window, cx| {
                form.update(cx, |form, cx| {
                    form.pending = false;
                    form.said = Some(match done {
                        Ok(_) => {
                            for secret in [&form.current, &form.next, &form.confirm] {
                                secret.state.update(cx, |state, cx| state.set_value("", window, cx));
                            }
                            (t!("preferences:passwordChanged").into(), true)
                        }
                        Err(_) => (t!("preferences:passwordChangeError").into(), false),
                    });
                    cx.notify();
                })
            });
        })
        .detach();
    }
}

impl Render for PasswordForm {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let field = |secret: &Secret, probe: &'static str, label: String| AuthField::new(&secret.state, probe, label);
        let empty = [&self.current, &self.next, &self.confirm]
            .iter()
            .any(|secret| secret.value(cx).is_empty());
        let eye = IconButton::new("password.toggle", if self.show { Icon::EyeSlash } else { Icon::Eye })
            .size(ButtonSize::Small)
            .on_click(cx.listener(|form, _, window, cx| {
                form.show = !form.show;
                for secret in [&form.current, &form.next, &form.confirm] {
                    let masked = !form.show;
                    secret
                        .state
                        .update(cx, |state, cx| state.set_masked(masked, window, cx));
                }
                cx.notify();
            }));
        div()
            .max_w(px(384.0))
            .flex()
            .flex_col()
            .gap(px(14.0))
            .child(field(&self.current, "password.current", t!("preferences:currentPassword")).trailing(eye))
            .child(field(&self.next, "password.next", t!("preferences:newPassword")))
            .child(field(
                &self.confirm,
                "password.confirm",
                t!("preferences:confirmNewPassword"),
            ))
            .children(self.said.clone().map(|(text, ok)| {
                div()
                    .text_size(px(14.0))
                    .text_color(if ok { p.status_success_fg } else { p.status_error_fg })
                    .child(text)
            }))
            .child(
                div().flex().child(
                    Button::new(
                        "password.save",
                        if self.pending {
                            t!("preferences:passwordChanging")
                        } else {
                            t!("common:save")
                        },
                    )
                    .variant(ButtonVariant::Solid)
                    .disabled(self.pending || empty)
                    .on_click(cx.listener(|form, _, window, cx| form.save(window, cx))),
                ),
            )
    }
}

/// La vue du formulaire, créée par la page.
pub fn password_form(window: &mut Window, cx: &mut gpui::App) -> gpui::Entity<PasswordForm> {
    cx.new(|cx| PasswordForm::new(window, cx))
}

impl super::page::SettingsPage {
    /// « Changer » à droite de la ligne ; ouvert, les champs dessous.
    pub(super) fn password_row(&self, cx: &mut Context<Self>) -> (Option<gpui::AnyElement>, Option<gpui::AnyElement>) {
        const FOLD: &str = "password";
        let open = self.open_folds.contains(FOLD);
        let label = if open {
            t!("mueSettings:security.hide")
        } else {
            t!("mueSettings:security.change")
        };
        let button = Button::new("settings.password", label)
            .size(ButtonSize::Small)
            .on_click(self.fold_click(FOLD.to_owned(), cx));
        let fields = open.then(|| div().pb(px(14.0)).child(self.password.clone()).into_any_element());
        (Some(button.into_any_element()), fields)
    }
}
