//! « Créer un compte » (`pages/Register.tsx`, route `/register`) : clé d'invitation (préremplie
//! par `?invite=`), nom, mot de passe et sa confirmation ; l'inscription part par le moteur
//! (`signup/register`), un refus se dit par son code. Réussie : retour à la connexion.
use gpui::{
    Context, Entity, IntoElement, ParentElement, Render, SharedString, Styled, Subscription, Task, Window, div,
    prelude::*, px,
};
use tentacle_client::{AccountsIntent, SignupIntent};
use tentacle_gpui_kit::components::{InputEvent, InputState};
use tentacle_gpui_kit::engine;
use tentacle_gpui_kit::{Icon, activity, bench, route, t, theme};

use super::refusal::register_refusal_text;
use crate::auth::{AlertTone, AuthButton, AuthField, AuthFrame, Secret, auth_alert, auth_layout};

pub struct RegisterPage {
    invite: Entity<InputState>,
    username: Entity<InputState>,
    password: Secret,
    confirm: Secret,
    /// La confirmation a perdu le focus une fois : l'écart se dit dès lors à chaque frappe.
    confirm_touched: bool,
    busy: bool,
    error: Option<SharedString>,
    pending: Option<Task<()>>,
    _inputs: Vec<Subscription>,
}

fn on_input(view: &mut RegisterPage, event: &InputEvent, cx: &mut Context<RegisterPage>) {
    match event {
        InputEvent::PressEnter { .. } => view.submit(cx),
        InputEvent::Change => cx.notify(),
        _ => {}
    }
}

impl RegisterPage {
    pub fn new(invite_key: Option<String>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let given = invite_key.unwrap_or_default();
        let prefilled = !given.is_empty();
        let invite = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("auth:inviteKeyPlaceholder"))
                .default_value(given)
        });
        let username = cx.new(|cx| InputState::new(window, cx).placeholder(t!("auth:usernamePlaceholder")));
        let (password, confirm) = (
            Secret::with_placeholder(t!("auth:passwordPlaceholder"), window, cx),
            Secret::with_placeholder(t!("auth:confirmPasswordPlaceholder"), window, cx),
        );
        // La clé déjà donnée : on commence par le nom.
        let first = if prefilled { &username } else { &invite };
        first.update(cx, |state, cx| state.focus(window, cx));
        let mut inputs: Vec<Subscription> = [&invite, &username, &password.state]
            .into_iter()
            .map(|state| cx.subscribe(state, |view, _, event: &InputEvent, cx| on_input(view, event, cx)))
            .collect();
        inputs.push(cx.subscribe(&confirm.state, |view, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Blur) {
                view.confirm_touched = true;
            }
            on_input(view, event, cx);
        }));
        Self {
            invite,
            username,
            password,
            confirm,
            confirm_touched: false,
            busy: false,
            error: None,
            pending: None,
            _inputs: inputs,
        }
    }

    fn values(&self, cx: &Context<Self>) -> [String; 4] {
        [
            self.invite.read(cx).value().to_string(),
            self.username.read(cx).value().to_string(),
            self.password.value(cx),
            self.confirm.value(cx),
        ]
    }

    fn submit(&mut self, cx: &mut Context<Self>) {
        let [invite_key, username, password, confirm] = self.values(cx);
        let incomplete = [&invite_key, &username, &password, &confirm]
            .iter()
            .any(|value| value.is_empty());
        if self.busy || incomplete || password != confirm {
            return;
        }
        self.busy = true;
        self.error = None;
        cx.notify();
        let client = engine::client(cx);
        let intent = SignupIntent::Register {
            server_url: None,
            invite_key,
            username,
            password,
        };
        self.pending = Some(cx.spawn(async move |view, cx| {
            let _flight = activity::track();
            let answer = client.ask(AccountsIntent::Signup(intent)).await;
            let _ = view.update(cx, |view, cx| {
                view.busy = false;
                match answer {
                    // Le compte existe : on s'y connecte.
                    Ok(_) => route::navigate("/login", cx),
                    Err(refused) => view.error = Some(register_refusal_text(&refused.code).into()),
                }
                cx.notify();
            });
        }));
    }
}

impl Render for RegisterPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let [invite, username, password, confirm] = self.values(cx);
        let mismatch = !confirm.is_empty() && password != confirm;
        let show_mismatch = mismatch && (self.confirm_touched || confirm.chars().count() >= password.chars().count());
        let incomplete = invite.is_empty() || username.is_empty() || password.is_empty() || confirm.is_empty();
        let password_eye = self
            .password
            .eye("auth.toggle-password", |view: &mut Self| &mut view.password, cx);
        let confirm_eye = self
            .confirm
            .eye("auth.toggle-confirm", |view: &mut Self| &mut view.confirm, cx);
        let form = div()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(
                AuthField::new(&self.invite, "reg-invite", t!("auth:inviteKey"))
                    .icon(Icon::Key)
                    .mono()
                    .hint(t!("auth:inviteKeyHint")),
            )
            .child(AuthField::new(&self.username, "reg-username", t!("auth:username")).icon(Icon::User))
            .child(
                AuthField::new(&self.password.state, "reg-password", t!("auth:password"))
                    .icon(Icon::Lock)
                    .trailing(password_eye),
            )
            .child(
                AuthField::new(&self.confirm.state, "reg-confirm", t!("auth:confirmPassword"))
                    .icon(Icon::Lock)
                    .error(show_mismatch.then(|| t!("auth:passwordMismatch").into()))
                    .trailing(confirm_eye),
            )
            .children(self.error.clone().map(|error| auth_alert(AlertTone::Error, error)))
            .child(
                AuthButton::new("auth.submit", t!("auth:createAccount"))
                    .loading(self.busy, t!("auth:creatingAccount"))
                    .disabled(incomplete || mismatch)
                    .on_click(cx.listener(|view, _, _, cx| view.submit(cx))),
            );
        let footer = div()
            .flex()
            .justify_center()
            .text_size(px(14.0))
            .line_height(px(20.0))
            .text_color(p.text_tertiary)
            // L'espace du texte courant, comme dans le paragraphe du web.
            .child(format!("{} ", t!("auth:alreadyHaveAccount")))
            .child(
                div()
                    .id("auth.sign-in")
                    .relative()
                    .children(bench::probe("auth.sign-in"))
                    .font_weight(theme::WEIGHT_SEMIBOLD)
                    .text_color(p.accent)
                    .cursor_pointer()
                    .hover(|style| style.underline())
                    .child(t!("auth:signIn"))
                    .on_click(|_, _, cx| route::navigate("/login", cx)),
            );
        auth_layout(
            AuthFrame {
                key: "register",
                title: t!("auth:joinTentacle").into(),
                subtitle: Some(t!("auth:invitationOnly").into()),
                header: None,
                body: form.into_any_element(),
                footer: Some(footer.into_any_element()),
            },
            window,
            cx,
        )
    }
}
