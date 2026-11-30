//! Le choix du serveur (`pages/AppConnect.tsx`) : UN champ — le moteur essaie l'adresse comme
//! serveur Tentacle ET comme Jellyfin (`connect/identify`) et dit ce qu'elle est. Dessous, les
//! Jellyfin que l'appareil connaît et ceux du réseau local (`connect/discover`), s'il y en a ; en tête,
//! les serveurs Tentacle trouvés sur le réseau (`rapid/discover`), qui mènent droit à leur connexion.
//!
//! La référence CEF n'a pas de connexion directe : mêmes mesures, mêmes gestes. Là où le moteur
//! a la connexion directe (compilée, H-11), le sous-titre, le libellé et l'aide disent « Jellyfin
//! ou Tentacle » (décision de Damien, 13/11) ; sans elle, le serveur Tentacle seul — « Connectez-vous
//! à votre serveur Tentacle » — et aucun Jellyfin proposé (le moteur n'en rend aucun).
use gpui::{
    Context, Entity, EventEmitter, IntoElement, ParentElement, Render, SharedString, Styled, Subscription, Task,
    Window, div, prelude::*, px,
};
use tentacle_client::{
    AddressKind, Client, ConnectAnswer, ConnectIntent, Identified, OfferedServer, RapidAnswer, RapidIntent, RapidServer,
};
use tentacle_gpui_kit::components::{InputEvent, InputState};
use tentacle_gpui_kit::engine::{self, Refused, Resource};
use tentacle_gpui_kit::{Icon, activity, bench, t, theme};

use super::Step;
use super::refusal::{address_failure_text, login_refusal_text};
use crate::auth::{AlertTone, AuthButton, AuthField, AuthFrame, auth_alert, auth_layout};

pub struct ChooseServer {
    address: Entity<InputState>,
    busy: bool,
    error: Option<SharedString>,
    offered: Resource<Vec<OfferedServer>>,
    /// Les serveurs Tentacle du réseau local, vérifiés par le moteur (`rapid/discover`, F-23).
    tentacles: Resource<Vec<RapidServer>>,
    pending: Option<Task<()>>,
    _input: Subscription,
}

impl EventEmitter<Step> for ChooseServer {}

async fn offered(client: Client) -> Result<Vec<OfferedServer>, Refused> {
    match client.ask(ConnectIntent::Discover { listen_ms: None }).await? {
        ConnectAnswer::Discover(found) => Ok(found.servers),
        _ => Ok(Vec::new()),
    }
}

async fn tentacles(client: Client) -> Result<Vec<RapidServer>, Refused> {
    match client.ask(RapidIntent::Discover { listen_ms: None }).await? {
        RapidAnswer::Discover(found) => Ok(found.servers),
        _ => Ok(Vec::new()),
    }
}

impl ChooseServer {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        // Cette étape n'existe qu'à la première installation (ou « Changer de serveur ») : l'écran
        // des nouveautés note la version courante ici, pour ne s'imposer qu'à la suivante (J-3,
        // `recordFreshInstall` d'Electron). Une version déjà notée n'est pas touchée.
        crate::whats_new::record_fresh_install(cx);
        let address = cx.new(|cx| InputState::new(window, cx).placeholder(t!("auth:serverUrlPlaceholder")));
        // Le champ a le focus à l'arrivée (`autoFocus`).
        address.update(cx, |state, cx| state.focus(window, cx));
        let input = cx.subscribe(&address, |this, _, event: &InputEvent, cx| match event {
            // Entrée = UN envoi.
            InputEvent::PressEnter { .. } => this.submit(None, cx),
            InputEvent::Change => cx.notify(),
            _ => {}
        });
        Self {
            address,
            busy: false,
            error: None,
            // Les serveurs connus, puis ceux du réseau : une fois, à l'arrivée.
            offered: Resource::load(cx, |view| &mut view.offered, offered),
            tentacles: Resource::load(cx, |view| &mut view.tentacles, tentacles),
            pending: None,
            _input: input,
        }
    }

    fn typed(&self, cx: &Context<Self>) -> String {
        self.address.read(cx).value().to_string()
    }

    /// Demande au moteur ce qu'est l'adresse (`chosen` : un serveur proposé, sinon la saisie).
    fn submit(&mut self, chosen: Option<String>, cx: &mut Context<Self>) {
        let address = chosen.unwrap_or_else(|| self.typed(cx));
        if address.trim().is_empty() || self.busy {
            return;
        }
        self.busy = true;
        self.error = None;
        cx.notify();
        let client = engine::client(cx);
        self.pending = Some(cx.spawn(async move |view, cx| {
            let _flight = activity::track();
            let answer = client.ask(ConnectIntent::Identify { address }).await;
            let _ = view.update(cx, |view, cx| view.identified(answer, cx));
        }));
    }

    fn identified(&mut self, answer: Result<ConnectAnswer, Refused>, cx: &mut Context<Self>) {
        self.busy = false;
        match answer {
            Ok(ConnectAnswer::Identify(found)) => self.follow(&found, cx),
            Ok(_) => self.error = Some(t!("auth:serverNotFoundRetry").into()),
            Err(refused) => self.error = Some(login_refusal_text(&refused.code).into()),
        }
        cx.notify();
    }

    fn follow(&mut self, found: &Identified, cx: &mut Context<Self>) {
        match (found.kind, found.url.clone()) {
            (AddressKind::Tentacle, Some(url)) => cx.emit(Step::Server(Some(url))),
            (AddressKind::Jellyfin, Some(url)) => cx.emit(Step::Direct(url)),
            _ => self.error = Some(address_failure_text(found).into()),
        }
    }

    /// Les serveurs proposés (cinq au plus) : `btn btn-soft w-full justify-between`.
    fn offered_list(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        let jellyfins = self.offered.get().cloned().unwrap_or_default();
        let tentacles = self.tentacles.get().cloned().unwrap_or_default();
        // Un serveur Tentacle trouvé sur le réseau d'abord : son adresse est déjà vérifiée.
        let rows: Vec<(bool, String, String)> = tentacles
            .into_iter()
            .map(|server| (true, server.address.clone(), server.name.unwrap_or(server.address)))
            .chain(jellyfins.into_iter().map(|server| {
                let name = server.name.unwrap_or_else(|| server.address.clone());
                (false, server.address, name)
            }))
            .collect();
        if rows.is_empty() {
            return None;
        }
        let p = theme::palette();
        let busy = self.busy;
        Some(
            div()
                .mt(px(24.0))
                .flex()
                .flex_col()
                .gap(px(8.0))
                .children(
                    rows.into_iter()
                        .take(5)
                        .enumerate()
                        .map(|(index, (tentacle, address, name))| {
                            let label = if tentacle {
                                t!("quickConnect:foundOnNetwork")
                            } else {
                                t!("pairing:directChoiceJellyfin")
                            };
                            div()
                                .id(("auth-offered", index))
                                .relative()
                                .children(bench::probe(format!("auth.offered.{index}")))
                                .h(px(40.0))
                                .px(px(18.0))
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap(px(8.0))
                                .rounded(theme::RADIUS_PILL)
                                .bg(p.fill_soft)
                                .text_size(px(14.0))
                                .line_height(px(14.0))
                                .font_weight(theme::WEIGHT_SEMIBOLD)
                                .when(busy, |row| row.opacity(0.45))
                                .when(!busy, |row| row.cursor_pointer().hover(|style| style.bg(p.fill_strong)))
                                .child(div().flex_none().text_color(p.text_tertiary).child(label))
                                .child(
                                    div()
                                        .min_w_0()
                                        .truncate()
                                        .font_weight(theme::WEIGHT_MEDIUM)
                                        .text_color(p.text_primary)
                                        .child(name),
                                )
                                .on_click(cx.listener(move |view, _, _, cx| {
                                    if tentacle {
                                        cx.emit(Step::Server(Some(address.clone())));
                                    } else {
                                        view.submit(Some(address.clone()), cx);
                                    }
                                }))
                        }),
                ),
        )
    }
}

impl Render for ChooseServer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let empty = self.typed(cx).trim().is_empty();
        // Les mots du champ : le serveur Tentacle seul, sauf là où le direct existe (H-11).
        let (label, hint, subtitle) = if super::direct_offered(cx) {
            (
                "auth:serverAddressAny",
                "auth:serverUrlHintAny",
                "auth:enterServerUrlAny",
            )
        } else {
            (
                "auth:serverAddress",
                "auth:serverUrlHint",
                "auth:enterServerUrlTentacle",
            )
        };
        let form = div()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(
                AuthField::new(&self.address, "server-url", t!(label))
                    .icon(Icon::Globe)
                    .hint(t!(hint)),
            )
            .children(self.error.clone().map(|error| auth_alert(AlertTone::Error, error)))
            .child(
                AuthButton::new("auth.submit", t!("auth:connectServer"))
                    .loading(self.busy, t!("auth:connecting"))
                    .disabled(empty)
                    .on_click(cx.listener(|view, _, _, cx| view.submit(None, cx))),
            );
        let body = div().child(form).children(self.offered_list(cx));
        auth_layout(
            AuthFrame {
                key: "choose",
                title: t!("auth:welcomeToTentacle").into(),
                subtitle: Some(t!(subtitle).into()),
                header: None,
                body: body.into_any_element(),
                footer: None,
            },
            window,
            cx,
        )
    }
}
