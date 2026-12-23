//! « Bonsoir. » — la connexion PAR LE SERVEUR TENTACLE (`session/loginServer`) : nom, mot de passe
//! (masqué, l'œil pour le voir, « oublié ? » en face de son libellé), « Connexion rapide » si le serveur
//! l'offre ; dessous, « Créer un compte », le serveur visé et « Changer de serveur ».
use gpui::{
    App, ClickEvent, Context, Entity, EventEmitter, IntoElement, ParentElement, Render, SharedString, Styled,
    Subscription, Task, Window, div, prelude::*, px,
};
use tentacle_client::{Client, RapidAnswer, RapidIntent, SessionAnswer, SessionIntent};
use tentacle_gpui_kit::components::{InputEvent, InputState, tip};
use tentacle_gpui_kit::engine::{self, Refused, Resource};
use tentacle_gpui_kit::{Icon, activity, icon, route, session, t, theme};

use super::Step;
use super::refusal::login_refusal_text;
use crate::auth::{
    AlertTone, AuthButton, AuthButtonKind, AuthField, AuthFrame, Secret, actions, aside, auth_alert, auth_layout, link,
};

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

    fn use_rapid(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let view = cx.new(|cx| super::rapid_code::RapidCodeView::new(self.server_url.clone(), cx));
        let back = cx.subscribe_in(
            &view,
            window,
            |login, _, _: &super::rapid_code::RapidCodeEvent, window, cx| {
                login.rapid = None;
                // Le formulaire revient : on y tape tout de suite.
                login.username.update(cx, |state, cx| state.focus(window, cx));
                cx.notify();
            },
        );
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
        // L'adresse EXACTE (hôte et chemin, H-16) : la règle du moteur.
        let host = self.server_url.as_deref().map(tentacle_client::server_address_label);
        div()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .child(aside(
                t!("auth:haveInviteKey"),
                link("auth.create-account", t!("auth:createAccount"), |_, _, cx| {
                    route::navigate("/register", cx)
                }),
            ))
            .child(server_line(host, cx.listener(|view, _, _, cx| view.change_server(cx))))
    }
}

/// Le serveur visé et « Changer de serveur », sous le formulaire. L'adresse coupée se lit entière au
/// survol (`title={host}`, H-6).
pub(super) fn server_line<F>(host: Option<String>, on_change: F) -> impl IntoElement + use<F>
where
    F: Fn(&ClickEvent, &mut Window, &mut App) + 'static,
{
    let p = theme::palette();
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(8.0))
        .text_size(px(14.0))
        .line_height(px(22.0))
        .text_color(p.text_tertiary)
        .children(host.map(|host| {
            div()
                .id("auth.server-host")
                .tooltip(tip(host.clone()))
                .flex()
                .items_center()
                .gap(px(7.0))
                .min_w_0()
                .child(icon(Icon::HardDrives, px(16.0), p.text_tertiary))
                .child(div().max_w(px(256.0)).truncate().child(host))
        }))
        .child(link("auth.change-server", t!("auth:changeServer"), on_change))
}

impl ServerLogin {
    fn form(&self, cx: &mut Context<Self>) -> gpui::Div {
        let (username, password) = self.values(cx);
        let invalid = self.error.as_ref().is_some_and(|(_, credentials)| *credentials);
        let eye = self
            .password
            .eye("auth.toggle-password", |view: &mut Self| &mut view.password, cx);
        let forgot = link(
            "auth.forgot",
            t!("mue:enter.lostPassword"),
            cx.listener(|view, _, _, cx| cx.emit(Step::Forgot(view.server_url.clone()))),
        );
        let rapid = self.rapid_offered.get().copied().unwrap_or(false).then(|| {
            AuthButton::new("auth.rapid.use", t!("mue:enter.quickConnect"))
                .kind(AuthButtonKind::Secondary)
                .icon(Icon::DeviceMobile)
                .on_click(cx.listener(|view, _, window, cx| view.use_rapid(window, cx)))
        });
        div()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(AuthField::new(&self.username, "username", t!("auth:username")))
            .child(
                AuthField::new(&self.password.state, "password", t!("auth:password"))
                    .invalid(invalid)
                    .aside(forgot)
                    .trailing(eye),
            )
            .children(self.error.clone().map(|(error, _)| auth_alert(AlertTone::Error, error)))
            .child(
                actions()
                    .child(
                        AuthButton::new("auth.submit", t!("auth:signIn"))
                            .loading(self.busy, t!("auth:signingIn"))
                            .disabled(username.is_empty() || password.is_empty())
                            .on_click(cx.listener(|view, _, window, cx| view.submit(window, cx))),
                    )
                    .children(rapid),
            )
    }
}

impl Render for ServerLogin {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Le code du nouvel appareil a son écran à lui, au même cadre.
        if let Some((rapid, _)) = &self.rapid {
            return rapid.clone().into_any_element();
        }
        let body = self.form(cx).into_any_element();
        let footer = self.footer(cx);
        auth_layout(
            AuthFrame {
                key: "server",
                title: super::greeting(),
                subtitle: Some(t!("mue:enter.lead").into()),
                header: super::expired::is_expired(cx)
                    .then(|| auth_alert(AlertTone::Info, t!("auth:sessionExpired")).into_any_element()),
                body,
                footer: Some(footer.into_any_element()),
            },
            window,
            cx,
        )
        .into_any_element()
    }
}
