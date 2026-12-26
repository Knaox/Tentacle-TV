//! Le CODE DE PROVISIONNEMENT (`ProvisioningCodeSection.tsx`), pour un administrateur sur « Jumeler
//! votre TV » : un code long et réutilisable qui jumelle une TV sans configuration au nom d'un
//! compte Jellyfin DÉDIÉ — désactivé par défaut ; l'activer exige une date d'expiration future ; en
//! LECTURE SEULE tant que l'URL publique du serveur n'est pas réglée. Le moteur :
//! `accounts/approveCode` › `provisioning`, `setProvisioning`, `regenerateProvisioning`. Le mot de
//! passe du compte dédié ne vit que dans son champ, vidé après l'envoi.
use gpui::{AppContext, ClipboardItem, Context, Entity, Window};
use tentacle_client::{
    AccountsAnswer, AccountsIntent, ApproveCodeAnswer, ApproveCodeIntent, ProvisioningOutcome, ProvisioningState,
};
use tentacle_gpui_kit::components::InputState;
use tentacle_gpui_kit::{device, engine, t};

use super::expiry::{iso_to_local_input, local_input_to_iso};

pub struct ProvisioningPanel {
    pub(super) state: Option<ProvisioningState>,
    pub(super) user: Entity<InputState>,
    /// `<input type="password">` de CEF : masqué, sans œil, « Mot de passe » en attente.
    pub(super) password: Entity<InputState>,
    pub(super) expiry: Entity<InputState>,
    pub(super) busy: bool,
    /// Le dernier mot (réussite ou refus) à côté des boutons.
    pub(super) said: Option<(String, bool)>,
    /// Le code vient d'être copié (« Code copié » sur le bouton).
    pub(super) copied: bool,
}

impl ProvisioningPanel {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let panel = Self {
            state: None,
            user: cx.new(|cx| InputState::new(window, cx).placeholder(t!("admin:provisioningAccountUser"))),
            password: cx.new(|cx| {
                InputState::new(window, cx)
                    .masked(true)
                    .placeholder(t!("admin:provisioningAccountPassword"))
            }),
            expiry: cx.new(|cx| InputState::new(window, cx).placeholder("AAAA-MM-JJ HH:MM")),
            busy: false,
            said: None,
            copied: false,
        };
        panel.ask(ApproveCodeIntent::Provisioning, false, window, cx);
        panel
    }

    /// Un geste au moteur ; `report` : dire « Sauvegardé » ou le refus.
    fn ask(&self, intent: ApproveCodeIntent, report: bool, window: &mut Window, cx: &mut Context<Self>) {
        let client = engine::client(cx);
        cx.spawn_in(window, async move |panel, cx| {
            let answer = client.ask(AccountsIntent::Approve(intent)).await;
            let _ = panel.update_in(cx, move |panel: &mut ProvisioningPanel, window, cx| {
                panel.settle(answer, report, window, cx)
            });
        })
        .detach();
    }

    fn settle(
        &mut self,
        answer: Result<AccountsAnswer, tentacle_gpui_kit::engine::Refused>,
        report: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.busy = false;
        let outcome = match answer {
            Ok(AccountsAnswer::Approve(
                ApproveCodeAnswer::Provisioning(outcome)
                | ApproveCodeAnswer::SetProvisioning(outcome)
                | ApproveCodeAnswer::RegenerateProvisioning(outcome),
            )) => Some(outcome),
            _ => None,
        };
        match outcome {
            Some(ProvisioningOutcome::State { state }) => {
                let shown = state
                    .expires_at
                    .as_deref()
                    .map(|at| iso_to_local_input(at, device::tz_offset_minutes()))
                    .unwrap_or_default();
                self.expiry.update(cx, |input, cx| input.set_value(&shown, window, cx));
                self.password.update(cx, |input, cx| input.set_value("", window, cx));
                self.state = Some(state);
                if report {
                    self.said = Some((t!("admin:saved"), true));
                }
            }
            Some(ProvisioningOutcome::Refused { message }) => {
                self.said = Some((message.unwrap_or_else(|| t!("admin:saveFailed")), false));
            }
            _ if report => self.said = Some((t!("admin:saveFailed"), false)),
            _ => {}
        }
        cx.notify();
    }

    /// « Activer » / « Désactiver » (`apply`) : la date exigée pour activer.
    pub(super) fn apply(&mut self, enabled: bool, window: &mut Window, cx: &mut Context<Self>) {
        let typed = self.expiry.read(cx).value().to_string();
        let expires_at = local_input_to_iso(&typed, device::tz_offset_minutes());
        if enabled && expires_at.is_none() {
            self.said = Some((t!("admin:provisioningExpiryRequired"), false));
            cx.notify();
            return;
        }
        let username = Some(self.user.read(cx).value().trim().to_owned()).filter(|user| !user.is_empty());
        let password = Some(self.password.read(cx).value().to_string()).filter(|secret| !secret.is_empty());
        self.busy = true;
        self.said = None;
        cx.notify();
        let intent = ApproveCodeIntent::SetProvisioning {
            enabled,
            expires_at,
            username,
            password,
        };
        self.ask(intent, true, window, cx);
    }

    /// « Régénérer le code » : un code neuf, désactivé.
    pub(super) fn regenerate(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.busy = true;
        self.said = None;
        cx.notify();
        self.ask(ApproveCodeIntent::RegenerateProvisioning, true, window, cx);
    }

    /// « Copier » : le résultat se lit sur le bouton.
    pub(super) fn copy(&mut self, cx: &mut Context<Self>) {
        if let Some(state) = &self.state {
            cx.write_to_clipboard(ClipboardItem::new_string(state.code.clone()));
            self.copied = true;
            cx.notify();
        }
    }
}
