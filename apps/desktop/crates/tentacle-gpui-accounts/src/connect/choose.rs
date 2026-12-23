//! Le choix du serveur (`pages/AppConnect.tsx`) : UN champ — le moteur essaie l'adresse comme
//! serveur Tentacle ET comme Jellyfin (`connect/identify`) et dit ce qu'elle est. Dessous, les
//! Jellyfin que l'appareil connaît et ceux du réseau local (`connect/discover`), s'il y en a ; en tête,
//! les serveurs Tentacle trouvés sur le réseau (`rapid/discover`), qui mènent droit à leur connexion.
//!
//! Là où le moteur a la connexion directe (compilée, H-11), le libellé et l'aide disent « Jellyfin ou
//! Tentacle » (décision de Damien, 13/11) ; sans elle, le serveur Tentacle seul, et aucun Jellyfin
//! proposé (le moteur n'en rend aucun).
use gpui::{
    Context, Div, Entity, EventEmitter, IntoElement, ParentElement, Render, SharedString, Styled, Subscription, Task,
    Window, div, prelude::*, px,
};
use tentacle_client::{
    AddressKind, Client, ConnectAnswer, ConnectIntent, Identified, OfferedServer, RapidAnswer, RapidIntent, RapidServer,
};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, InputEvent, InputState, panel};
use tentacle_gpui_kit::engine::{self, Refused, Resource};
use tentacle_gpui_kit::{Icon, activity, bench, icon, t, theme};

use super::Step;
use super::refusal::{address_failure_text, login_refusal_text};
use crate::auth::{AlertTone, AuthButton, AuthField, AuthFrame, actions, auth_alert, auth_layout};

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

    /// Les serveurs proposés (cinq au plus) : un panneau à lignes (`.pan`, `.ln`) — d'où il vient, son
    /// nom et sa version, « Choisir ».
    fn offered_list(&self, cx: &mut Context<Self>) -> Option<Div> {
        let jellyfins = self.offered.get().cloned().unwrap_or_default();
        let tentacles = self.tentacles.get().cloned().unwrap_or_default();
        // Un serveur Tentacle trouvé sur le réseau d'abord : son adresse est déjà vérifiée.
        let rows: Vec<Offer> = tentacles
            .into_iter()
            .map(Offer::tentacle)
            .chain(jellyfins.into_iter().map(Offer::jellyfin))
            .take(5)
            .collect();
        if rows.is_empty() {
            return None;
        }
        let busy = self.busy;
        let lines = rows.into_iter().enumerate().map(|(index, offer)| {
            let Offer {
                tentacle,
                address,
                origin,
                detail,
            } = offer;
            offer_line(index, origin, detail).child(
                Button::new(("auth.offered", index), t!("mue:enter.choose"))
                    .size(ButtonSize::Small)
                    .variant(ButtonVariant::Soft)
                    .disabled(busy)
                    .on_click(cx.listener(move |view, _, _, cx| {
                        if tentacle {
                            cx.emit(Step::Server(Some(address.clone())));
                        } else {
                            view.submit(Some(address.clone()), cx);
                        }
                    })),
            )
        });
        Some(panel().px(px(18.0)).py(px(6.0)).children(lines))
    }
}

/// Un serveur proposé, prêt à écrire.
struct Offer {
    tentacle: bool,
    address: String,
    origin: String,
    detail: String,
}

/// « Salon, Tentacle 1.52.0 » : le nom (sinon l'adresse), puis le serveur et sa version s'il la dit.
fn detail(name: Option<String>, address: &str, kind: &str, version: Option<String>) -> String {
    let name = name.unwrap_or_else(|| tentacle_client::server_address_label(address));
    match version {
        Some(version) => format!("{name}, {kind} {version}"),
        None => format!("{name}, {kind}"),
    }
}

impl Offer {
    fn tentacle(server: RapidServer) -> Self {
        Self {
            tentacle: true,
            origin: t!("mue:enter.found"),
            detail: detail(server.name, &server.address, "Tentacle", server.version),
            address: server.address,
        }
    }

    fn jellyfin(server: OfferedServer) -> Self {
        let origin = if server.on_network {
            "mue:enter.found"
        } else {
            "mue:enter.known"
        };
        Self {
            tentacle: false,
            origin: t!(origin),
            detail: detail(server.name, &server.address, "Jellyfin", server.version),
            address: server.address,
        }
    }
}

fn offer_line(index: usize, origin: String, detail: String) -> Div {
    let p = theme::palette();
    div()
        .relative()
        .children(bench::probe(format!("auth.offered-line.{index}")))
        .py(px(12.0))
        .when(index > 0, |line| line.border_t_1().border_color(p.border_subtle))
        .flex()
        .items_center()
        .gap(px(14.0))
        .child(icon(Icon::HardDrives, px(20.0), p.text_primary))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .text_size(px(15.0))
                        .line_height(px(21.0))
                        .font_weight(theme::WEIGHT_SEMIBOLD)
                        .child(origin),
                )
                .child(
                    div()
                        .truncate()
                        .text_size(px(14.0))
                        .line_height(px(20.0))
                        .text_color(p.text_tertiary)
                        .child(detail),
                ),
        )
}

impl Render for ChooseServer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let empty = self.typed(cx).trim().is_empty();
        // Les mots du champ : le serveur Tentacle seul, sauf là où le direct existe (H-11).
        let (label, hint) = if super::direct_offered(cx) {
            ("auth:serverAddressAny", "auth:serverUrlHintAny")
        } else {
            ("auth:serverAddress", "auth:serverUrlHint")
        };
        // `AuthFrame` écarte ses enfants de 16 : le champ, le refus, les serveurs, le bouton.
        let form = div()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(AuthField::new(&self.address, "server-url", t!(label)).hint(t!(hint)))
            .children(self.error.clone().map(|error| auth_alert(AlertTone::Error, error)))
            .children(self.offered_list(cx))
            .child(
                actions().child(
                    AuthButton::new("auth.submit", t!("auth:connectServer"))
                        .loading(self.busy, t!("auth:connecting"))
                        .disabled(empty)
                        .on_click(cx.listener(|view, _, _, cx| view.submit(None, cx))),
                ),
            );
        auth_layout(
            AuthFrame {
                key: "choose",
                title: t!("mue:enter.where").into(),
                subtitle: Some(t!("mue:enter.onlyOnce").into()),
                header: None,
                body: form.into_any_element(),
                footer: None,
            },
            window,
            cx,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::detail;

    #[test]
    fn a_found_server_says_its_name_and_its_version() {
        let named = detail(
            Some("Salon".to_owned()),
            "http://192.168.1.20",
            "Tentacle",
            Some("1.52.0".to_owned()),
        );
        assert_eq!(named, "Salon, Tentacle 1.52.0");
        assert_eq!(
            detail(None, "http://192.168.1.20:8096", "Jellyfin", None),
            "192.168.1.20:8096, Jellyfin"
        );
    }
}
