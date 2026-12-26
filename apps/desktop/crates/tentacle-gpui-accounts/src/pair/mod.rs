//! « CONNEXION RAPIDE » (`pages/PairDevice.tsx`) — `/pair-device`, REC-12. Avec un serveur : le
//! code de quatre caractères de la TV, confirmé sur ce serveur sinon au relais public (le moteur :
//! `accounts/pairTv`), « Le code expire après 5 minutes… », puis MES appareils jumelés (révocables).
//! Sans serveur (`account.pairTv` rendu par Jellyfin) : le code Quick Connect de six chiffres que
//! la TV affiche, approuvé au nom du compte (`accounts/approveCode`). Le dernier caractère tapé (ou
//! un code collé) lance le jumelage (`useAutoSubmitPairingCode`) ; le bouton reste.
//! En direct (F-19) la page EST la « Connexion rapide » de Jellyfin, pour n'importe quel appareil :
//! son nom, ses phrases et la longueur du code viennent du moteur (`pair_entry`, d'après qui rend
//! la fonction), jamais d'ici. Devant un serveur qui l'offre (`rapid/entry`, F-23), la page est la
//! « Connexion rapide » du serveur (`rapid`) : n'importe quel appareil, sa confirmation. S'il sait aussi inviter
//! (`RapidEntry::invite`), la page a deux sens : taper le code d'un appareil, ou en montrer un à un téléphone (`invite`).
mod admin;
mod cells;
mod confirm;
mod expiry;
mod invite;
mod invite_view;
mod mine;
mod mine_view;
mod outcome;
mod provisioning;
mod provisioning_view;
mod rapid;
mod rapid_view;
mod steps;
mod view;

use gpui::{App, AppContext, Context, Entity, FocusHandle, KeyDownEvent};
use tentacle_client::{
    AccountActionAnswer, AccountActionIntent, AccountsAnswer, AccountsIntent, AdminPairedDevice, ApproveCodeAnswer,
    ApproveCodeIntent, ApproveOutcome, Client, PairTvOutcome, PairedDevice, SessionMode,
};
use tentacle_gpui_kit::engine::{Refused, Resource};
use tentacle_gpui_kit::{engine, route, session, t};

/// L'adresse de la page.
pub const PATH: &str = "/pair-device";

#[derive(Clone, PartialEq)]
pub(crate) enum Status {
    Idle,
    Pairing,
    Success(String),
    Error(String),
}

pub struct PairPage {
    pub(crate) focus: FocusHandle,
    /// Sans serveur : Quick Connect (six chiffres).
    pub(crate) direct: bool,
    pub(crate) code: String,
    pub(crate) status: Status,
    /// Avec un serveur : l'adresse qu'une TV joindrait (`None` dedans : jumelage impossible).
    pub(crate) address: Resource<Option<String>>,
    pub(crate) devices: Resource<Vec<PairedDevice>>,
    /// Un ADMINISTRATEUR (avec un serveur) : tous les appareils et le code de provisionnement, à la
    /// place de « Mes appareils » (`PairDevice.tsx`).
    pub(crate) admin: bool,
    pub(crate) all_devices: Resource<Vec<AdminPairedDevice>>,
    /// La carte des appareils est dépliée (repliée par défaut).
    pub(crate) devices_open: bool,
    pub(crate) provisioning: Option<Entity<provisioning::ProvisioningPanel>>,
    /// Avec un serveur qui l'offre (`rapid/entry`) : la « Connexion rapide » remplace le code de la TV.
    pub(crate) rapid: Option<Entity<rapid::RapidPanel>>,
    /// « Connecter un téléphone » est choisi : le code montré ici ; quitté, il ne vaut plus rien.
    pub(crate) invite: Option<Entity<invite::InvitePanel>>,
    /// La connexion rapide existe sur ce serveur mais l'administration l'a coupée : dit au-dessus du code.
    pub(crate) rapid_off: bool,
    /// Le serveur n'a pas encore dit s'il l'offre : ni l'un ni l'autre code ne se montre.
    pub(crate) asking: bool,
    /// Les outils d'administration sont dépliés.
    pub(crate) admin_open: bool,
}

async fn read_address(client: Client) -> Result<Option<String>, Refused> {
    match client
        .ask(AccountsIntent::Approve(ApproveCodeIntent::PairingAddress))
        .await?
    {
        AccountsAnswer::Approve(ApproveCodeAnswer::PairingAddress(address)) => Ok(address),
        _ => Err(Refused::internal()),
    }
}

pub(crate) async fn read_devices(client: Client) -> Result<Vec<PairedDevice>, Refused> {
    match client
        .ask(AccountsIntent::Action(AccountActionIntent::PairedDevices))
        .await?
    {
        AccountsAnswer::Action(AccountActionAnswer::PairedDevices { devices }) => Ok(devices),
        _ => Err(Refused::internal()),
    }
}

/// Le refus d'un code, en mots (`PairDevice.tsx` › `handleSubmit`, `pair_tv.rs` du bureau Dioxus).
fn said_server(outcome: PairTvOutcome) -> Status {
    match outcome {
        PairTvOutcome::Paired => Status::Success(t!("mue:connect.tvDone")),
        PairTvOutcome::BadCode | PairTvOutcome::InvalidCode => Status::Error(t!("pairing:codeInvalid")),
        PairTvOutcome::Refused { code, max_sessions } => Status::Error(t!(
            &format!("accountAccess:refusals.{code}"),
            count = max_sessions.unwrap_or(1.0) as i64
        )),
        PairTvOutcome::NoAddress | PairTvOutcome::RelayFailed => Status::Error(t!("pairing:relayError")),
    }
}

/// Ce qu'est devenu un code de connexion rapide, dans les mots du moteur (l'appareil, jamais « la TV »).
fn said_direct(outcome: ApproveOutcome) -> Status {
    let said = t!(tentacle_client::quick_connect_outcome_key(outcome));
    match outcome {
        ApproveOutcome::Approved | ApproveOutcome::AlreadyApproved => Status::Success(said),
        _ => Status::Error(said),
    }
}

impl PairPage {
    pub fn new(window: &mut gpui::Window, cx: &mut Context<Self>) -> Self {
        let direct = session::view(cx).is_some_and(|view| view.mode == SessionMode::Direct);
        let admin = !direct && session::view(cx).is_some_and(|view| view.is_admin);
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        if !direct {
            let client = engine::client(cx);
            cx.spawn_in(window, async move |page, cx| {
                let entry = rapid::read_entry(client).await;
                let _ = page.update_in(cx, |page, window, cx| {
                    match entry {
                        Ok(entry) => {
                            let rapid = cx.new(|cx| rapid::RapidPanel::new(entry, window, cx));
                            // Les trois temps et mes appareils se lisent dans ce qu'il fait.
                            cx.observe(&rapid, |_, _, cx| cx.notify()).detach();
                            page.rapid = Some(rapid);
                        }
                        Err(off) => page.rapid_off = off,
                    }
                    page.asking = false;
                    cx.notify();
                });
            })
            .detach();
        }
        Self {
            rapid: None,
            invite: None,
            rapid_off: false,
            asking: !direct,
            admin_open: false,
            admin,
            all_devices: if admin {
                Resource::load(cx, |page| &mut page.all_devices, admin::read_all_devices)
            } else {
                Resource::idle()
            },
            devices_open: false,
            provisioning: admin.then(|| cx.new(|cx| provisioning::ProvisioningPanel::new(window, cx))),
            focus,
            direct,
            code: String::new(),
            status: Status::Idle,
            address: if direct {
                Resource::idle()
            } else {
                Resource::load(cx, |page| &mut page.address, read_address)
            },
            devices: if direct {
                Resource::idle()
            } else {
                Resource::load(cx, |page| &mut page.devices, read_devices)
            },
        }
    }

    pub(crate) fn length(&self) -> usize {
        if self.direct { 6 } else { 4 }
    }

    /// Un caractère du code : capitales et chiffres (serveur), chiffres (Quick Connect).
    fn accept(&self, character: char) -> Option<char> {
        let upper = character.to_ascii_uppercase();
        let fits = if self.direct {
            upper.is_ascii_digit()
        } else {
            upper.is_ascii_alphanumeric()
        };
        fits.then_some(upper)
    }

    fn type_text(&mut self, text: &str, cx: &mut Context<Self>) {
        if self.status == Status::Pairing || matches!(self.status, Status::Success(_)) {
            return;
        }
        // Corriger après un refus remet au repos : le code repart (`backToIdle`).
        if matches!(self.status, Status::Error(_)) {
            self.status = Status::Idle;
        }
        let accepted: Vec<char> = text.chars().filter_map(|character| self.accept(character)).collect();
        for character in accepted {
            if self.code.len() < self.length() {
                self.code.push(character);
            }
        }
        cx.notify();
        if self.code.len() == self.length() {
            self.submit(cx);
        }
    }

    pub(crate) fn key_down(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        // La connexion rapide a son propre champ : la page ne compose plus de code.
        if self.rapid.is_some() {
            return;
        }
        let stroke = &event.keystroke;
        if stroke.modifiers.platform && stroke.key == "v" {
            let pasted = cx
                .read_from_clipboard()
                .and_then(|item| item.text())
                .unwrap_or_default();
            self.code.clear();
            self.type_text(&pasted, cx);
            return;
        }
        match stroke.key.as_str() {
            "backspace" => {
                if matches!(self.status, Status::Idle | Status::Error(_)) {
                    self.status = Status::Idle;
                    self.code.pop();
                    cx.notify();
                }
            }
            "enter" => self.submit(cx),
            _ => {
                if let Some(typed) = stroke.key_char.clone().filter(|_| !stroke.modifiers.platform) {
                    self.type_text(&typed, cx);
                }
            }
        }
    }

    pub(crate) fn submit(&mut self, cx: &mut Context<Self>) {
        if self.code.len() != self.length() || self.status != Status::Idle {
            return;
        }
        self.status = Status::Pairing;
        cx.notify();
        let (client, code, direct) = (engine::client(cx), self.code.clone(), self.direct);
        cx.spawn(async move |page, cx| {
            let status = if direct {
                match client
                    .ask(AccountsIntent::Approve(ApproveCodeIntent::ApproveCode { code }))
                    .await
                {
                    Ok(AccountsAnswer::Approve(ApproveCodeAnswer::ApproveCode(outcome))) => said_direct(outcome),
                    _ => Status::Error(t!("pairing:quick.failed")),
                }
            } else {
                match client
                    .ask(AccountsIntent::Approve(ApproveCodeIntent::PairTv { code }))
                    .await
                {
                    Ok(AccountsAnswer::Approve(ApproveCodeAnswer::PairTv(outcome))) => said_server(outcome),
                    _ => Status::Error(t!("pairing:relayError")),
                }
            };
            page.update(cx, |page, cx| {
                let paired = matches!(status, Status::Success(_));
                page.status = status;
                // Une ligne d'appareil vient de naître : la liste se relit.
                if paired && !page.direct {
                    page.devices.reload(cx, |page| &mut page.devices, read_devices);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// « Réessayer » : le code repart de zéro.
    pub(crate) fn reset(&mut self, cx: &mut Context<Self>) {
        self.code.clear();
        self.status = Status::Idle;
        cx.notify();
    }

    /// La liste de MES appareils se relit (un appareil révoqué).
    pub(crate) fn reload_devices(&mut self, cx: &mut Context<Self>) {
        self.devices.reload(cx, |page| &mut page.devices, read_devices);
    }
}

pub fn register(cx: &mut App) {
    route::register(cx, PATH, |_, _, window, cx| {
        cx.new(|cx| PairPage::new(window, cx)).into()
    });
}
