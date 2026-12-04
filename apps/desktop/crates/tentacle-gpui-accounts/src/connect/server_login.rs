//! La connexion PAR LE SERVEUR TENTACLE (`pages/Login.tsx`, `session/loginServer`) : nom, mot de
//! passe (masqué, l'œil pour le voir), « Mot de passe oublié ? » ; sous la carte, « Créer un
//! compte », le serveur visé et « Changer de serveur ».
use gpui::{
    Context, Entity, EventEmitter, IntoElement, ParentElement, Render, SharedString, Styled, Subscription, Task,
    Window, div, prelude::*, px,
};
use tentacle_client::{Client, RapidAnswer, RapidIntent, SessionAnswer, SessionIntent};
use tentacle_gpui_kit::components::{InputEvent, InputState};
use tentacle_gpui_kit::engine::{self, Refused, Resource};
use tentacle_gpui_kit::{Icon, activity, bench, icon, route, session, t, theme};

use super::Step;
use super::refusal::login_refusal_text;
use crate::auth::{AlertTone, AuthButton, AuthField, AuthFrame, Secret, auth_alert, auth_layout, text_button};

pub struct ServerLogin {
    server_url: Option<String>,
    username: Entity<InputState>,
    password: Secret,
    busy: bool,
    /// Le refus en mots, et s'il vise les identifiants (le mot de passe se resélectionne).
    error: Option<(SharedString, bool)>,
    pending: Option<Task<()>>,
    _inputs: [Subscription; 2],
    /// « Utiliser la connexion rapide » : le code du nouvel appareil remplace le formulaire (F-23).
    rapid: Option<(Entity<super::rapid_code::RapidCodeView>, Subscription)>,
    /// Ce serveur offre-t-il la connexion rapide (`rapid/offer`, I-14) ? Sans la capacité
    /// `account.quickConnect` déclarée, l'entrée n'existe pas (règle des capacités).
    rapid_offered: Resource<bool>,
}

/// L'offre du serveur visé ; aucun serveur connu : pas d'entrée (le relais seul ne suffit pas).
async fn rapid_offered(client: Client, server_url: Option<String>) -> Result<bool, Refused> {
    let Some(server_url) = server_url else {
        return Ok(false);
    };
    match client.ask(RapidIntent::Offer { server_url }).await? {
        RapidAnswer::Offer(offered) => Ok(offered),
        _ => Ok(false),
    }
}

impl EventEmitter<Step> for ServerLogin {}

fn on_input(view: &mut ServerLogin, event: &InputEvent, window: &mut Window, cx: &mut Context<ServerLogin>) {
    match event {
        // Entrée dans un champ = UN envoi.
        InputEvent::PressEnter { .. } => view.submit(window, cx),
        InputEvent::Change => cx.notify(),
        _ => {}
    }
}

impl ServerLogin {
    pub fn new(server_url: Option<String>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let username = cx.new(|cx| InputState::new(window, cx).placeholder(t!("auth:usernamePlaceholder")));
        let password = Secret::with_placeholder(t!("auth:passwordPlaceholder"), window, cx);
        username.update(cx, |state, cx| state.focus(window, cx));
        let inputs = [
            cx.subscribe_in(&username, window, |view, _, event: &InputEvent, window, cx| {
                on_input(view, event, window, cx);
            }),
            cx.subscribe_in(&password.state, window, |view, _, event: &InputEvent, window, cx| {
                on_input(view, event, window, cx);
            }),
        ];
        let target = server_url.clone();
        Self {
            rapid_offered: Resource::load(
                cx,
                |view| &mut view.rapid_offered,
                move |client| rapid_offered(client, target),
            ),
            server_url,
            username,
            password,
            busy: false,
            error: None,
            pending: None,
            _inputs: inputs,
            rapid: None,
        }
    }

    fn use_rapid(&mut self, cx: &mut Context<Self>) {
        let view = cx.new(|cx| super::rapid_code::RapidCodeView::new(self.server_url.clone(), cx));
        let back = cx.subscribe(&view, |login, _, _: &super::rapid_code::RapidCodeEvent, cx| {
            login.rapid = None;
            cx.notify();
        });
        self.rapid = Some((view, back));
        cx.notify();
    }

    fn values(&self, cx: &Context<Self>) -> (String, String) {
        (self.username.read(cx).value().to_string(), self.password.value(cx))
    }

    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (username, password) = self.values(cx);
        if self.busy || username.is_empty() || password.is_empty() {
            return;
        }
        self.busy = true;
        self.error = None;
        cx.notify();
        let client = engine::client(cx);
        let intent = SessionIntent::LoginServer {
            server_url: self.server_url.clone(),
            username,
            password,
        };
        self.pending = Some(cx.spawn_in(window, async move |view, cx| {
            let _flight = activity::track();
            let answer = client.ask(intent).await;
            let _ = view.update_in(cx, |view, window, cx| view.answered(answer, window, cx));
        }));
    }

    fn answered(&mut self, answer: Result<SessionAnswer, Refused>, window: &mut Window, cx: &mut Context<Self>) {
        self.busy = false;
        match answer {
            // La session est ouverte : la garde des routes mène à l'accueil.
            Ok(SessionAnswer::LoginServer(view)) => {
                super::expired::clear(cx);
                // La garde des routes sait la session ouverte ICI : « Qui regarde ? » se demande au
                // serveur (K-17 : une famille peut être née depuis la dernière connexion).
                session::set_status(Some(view), cx);
            }
            Ok(_) => self.error = Some((t!("auth:loginFailed").into(), false)),
            Err(refused) => {
                let credentials = refused.code == "invalid_credentials";
                self.error = Some((login_refusal_text(&refused.code).into(), credentials));
                if credentials {
                    // Identifiants refusés : le mot de passe se resélectionne, prêt à être retapé.
                    self.password.state.update(cx, |state, cx| {
                        state.focus(window, cx);
                        state.select_all(window, cx);
                    });
                }
            }
        }
        cx.notify();
    }

    /// « Changer de serveur » : le moteur oublie le serveur, puis le champ de l'adresse.
    fn change_server(&mut self, cx: &mut Context<Self>) {
        let client = engine::client(cx);
        self.pending = Some(cx.spawn(async move |view, cx| {
            let _ = client.ask(SessionIntent::ChangeServer).await;
            let _ = view.update(cx, |_, cx| cx.emit(Step::Choose));
        }));
    }

    fn footer(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let p = theme::palette();
        // L'adresse EXACTE (hôte et chemin, H-16) : la règle du moteur.
        let host = self.server_url.as_deref().map(tentacle_client::server_address_label);
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(8.0))
            .child(
                div()
                    .flex()
                    .text_size(px(14.0))
                    .line_height(px(20.0))
                    .text_color(p.text_tertiary)
                    // L'espace du texte courant, comme dans le paragraphe du web.
                    .child(format!("{} ", t!("auth:haveInviteKey")))
                    .child(
                        div()
                            .id("auth.create-account")
                            .relative()
                            .children(bench::probe("auth.create-account"))
                            .font_weight(theme::WEIGHT_SEMIBOLD)
                            .text_color(p.accent)
                            .cursor_pointer()
                            .hover(|style| style.underline())
                            .child(t!("auth:createAccount"))
                            .on_click(|_, _, cx| route::navigate("/register", cx)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_center()
                    .gap_x(px(8.0))
                    .text_size(px(13.0))
                    .line_height(px(19.5))
                    .text_color(p.text_tertiary)
                    .children(host.map(|host| {
                        div()
                            .id("auth.server-host")
                            // Coupée à 256, l'adresse se lit ENTIÈRE au survol (`title={host}`, H-6).
                            .tooltip(tentacle_gpui_kit::components::tip(host.clone()))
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
                                    .child(host),
                            )
                    }))
                    .child(text_button(
                        "auth.change-server",
                        t!("auth:changeServer"),
                        None,
                        cx.listener(|view, _, _, cx| view.change_server(cx)),
                    )),
            )
    }
}

impl Render for ServerLogin {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (username, password) = self.values(cx);
        let invalid = self.error.as_ref().is_some_and(|(_, credentials)| *credentials);
        let eye = self
            .password
            .eye("auth.toggle-password", |view: &mut Self| &mut view.password, cx);
        let form = div()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(AuthField::new(&self.username, "username", t!("auth:username")).icon(Icon::User))
            .child(
                div()
                    .child(
                        AuthField::new(&self.password.state, "password", t!("auth:password"))
                            .icon(Icon::Lock)
                            .invalid(invalid)
                            .trailing(eye),
                    )
                    .child(
                        // `-mr-2` : le lien déborde de 8 à droite du champ.
                        div().mt(px(4.0)).mr(px(-8.0)).flex().justify_end().child(text_button(
                            "auth.forgot",
                            t!("auth:forgotPassword"),
                            None,
                            cx.listener(|view, _, _, cx| cx.emit(Step::Forgot(view.server_url.clone()))),
                        )),
                    ),
            )
            .children(self.error.clone().map(|(error, _)| auth_alert(AlertTone::Error, error)))
            .child(
                AuthButton::new("auth.submit", t!("auth:signIn"))
                    .loading(self.busy, t!("auth:signingIn"))
                    .disabled(username.is_empty() || password.is_empty())
                    .on_click(cx.listener(|view, _, window, cx| view.submit(window, cx))),
            )
            .children(self.rapid_offered.get().copied().unwrap_or(false).then(|| {
                div().flex().justify_center().child(text_button(
                    "auth.rapid.use",
                    t!("quickConnect:use"),
                    None,
                    cx.listener(|view, _, _, cx| view.use_rapid(cx)),
                ))
            }));
        let body = match &self.rapid {
            Some((rapid, _)) => rapid.clone().into_any_element(),
            None => form.into_any_element(),
        };
        let footer = self.footer(cx);
        auth_layout(
            AuthFrame {
                key: "server",
                title: t!("auth:signInTitle").into(),
                subtitle: Some(t!("auth:signInSubtitle").into()),
                // `mb-5` sous l'avis de session expirée.
                header: super::expired::is_expired(cx).then(|| {
                    auth_alert(AlertTone::Info, t!("auth:sessionExpired"))
                        .mb(px(20.0))
                        .into_any_element()
                }),
                body,
                footer: Some(footer.into_any_element()),
            },
            window,
            cx,
        )
    }
}
