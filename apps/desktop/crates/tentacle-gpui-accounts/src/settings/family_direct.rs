//! LA FAMILLE EN DIRECT (D-26 ; décision de Damien du 13/11 : « Famille EN DIRECT voulue ») — la
//! famille gardée chez Jellyfin (`family::direct` du moteur, `docs/FAMILLE-DIRECT.md`), dans la
//! carte de Réglages › Famille, aux lignes de celle du serveur (`family_card::row`). Le MOTEUR dit
//! ce qui est permis (`can_found`, `joinable`, `guests_block`, les gestes de chaque profil) ; ce
//! qu'un serveur seul sait faire (inviter un compte depuis un autre appareil, droits fins, contrôle
//! parental, bibliothèques d'un invité) n'existe pas ici.
use gpui::{App, AppContext, Context, Entity, WeakEntity};
use tentacle_client::{
    AccountRef, AccountsAnswer, AccountsIntent, Client, DirectAccountsAnswer, DirectAccountsIntent, DirectFamilyAnswer,
    DirectFamilyIntent, DirectFamilyView, FamilyAnswer, FamilyIntent, ProfileRefusal,
};
use tentacle_gpui_kit::components::{ConfirmSpec, confirm_dialog, modal};
use tentacle_gpui_kit::{engine, t};

use super::page::SettingsPage;

/// La vue rendue, quel que soit le geste qui l'a demandée.
pub(crate) fn view_of(answer: FamilyAnswer) -> Option<DirectFamilyView> {
    let FamilyAnswer::Direct(answer) = answer else {
        return None;
    };
    Some(*match answer {
        DirectFamilyAnswer::DirectFamily(view)
        | DirectFamilyAnswer::DirectFamilyFound(view)
        | DirectFamilyAnswer::DirectFamilyJoin(view)
        | DirectFamilyAnswer::DirectFamilyLeave(view)
        | DirectFamilyAnswer::DirectFamilyRemoveMember(view)
        | DirectFamilyAnswer::DirectFamilySetMember(view)
        | DirectFamilyAnswer::DirectFamilyCreateGuest(view)
        | DirectFamilyAnswer::DirectFamilyRemoveGuest(view)
        | DirectFamilyAnswer::DirectFamilyBringGuest(view)
        | DirectFamilyAnswer::DirectFamilySetGuestPin(view)
        | DirectFamilyAnswer::DirectFamilyDissolve(view) => view,
    })
}

/// Un refus du moteur, dans les mots de l'espace `familyDirect`.
pub(crate) fn refusal_text(code: &str) -> String {
    let key = match code {
        "family.not_owner" => "familyDirect:error.notOwner",
        "family.jellyfin_unavailable" => "familyDirect:error.unavailable",
        "family.jellyfin_refused" => "familyDirect:error.refused",
        "family.full" | "family.guests_full" => "familyDirect:error.full",
        "family.already_in_family" | "family.already_member" => "familyDirect:error.already",
        "family.pin_format" => "familyDirect:error.pinFormat",
        "family.direct_guests_need_admin" => "familyDirect:guestsNotAdministrator",
        "family.direct_read_only" => "familyDirect:readOnly",
        "family.direct_quick_connect_off" => "familyDirect:error.quickConnectOff",
        "family.direct_guest_unverified" => "familyDirect:error.guestUnverified",
        _ => "familyDirect:error.failed",
    };
    tentacle_gpui_kit::i18n::tr(key)
}

/// Où un dialogue de la Famille (invité, code PIN) rend son geste : la famille du SERVEUR (la page
/// la relit) ou celle gardée chez Jellyfin (le volet prend la vue que le moteur rend).
#[derive(Clone)]
pub enum FamilyTarget {
    Server(WeakEntity<SettingsPage>),
    Direct(WeakEntity<DirectFamilyPane>),
}

impl FamilyTarget {
    /// Le geste a abouti : la famille se montre telle qu'elle est devenue.
    pub fn settle(&self, view: Option<DirectFamilyView>, cx: &mut App) {
        match self {
            Self::Server(page) => {
                page.update(cx, |page, cx| page.reload_family(cx)).ok();
            }
            Self::Direct(pane) => {
                pane.update(cx, |pane, cx| match view {
                    Some(view) => pane.show(view, cx),
                    None => pane.reload(cx),
                })
                .ok();
            }
        }
        crate::profiles::offer::refresh(cx);
    }

    /// Un refus, en mots.
    pub fn refusal(&self, code: &str) -> String {
        match self {
            Self::Server(_) => super::own_pin::refusal_text(code),
            Self::Direct(_) => refusal_text(code),
        }
    }
}

pub struct DirectFamilyPane {
    pub(super) view: Option<DirectFamilyView>,
    /// Le dernier refus, en mots.
    pub(super) error: Option<String>,
    pub(super) busy: bool,
    /// Le profil dont le panneau est ouvert.
    pub(super) open: Option<String>,
}

impl DirectFamilyPane {
    pub fn create(cx: &mut Context<SettingsPage>) -> Entity<Self> {
        cx.new(|cx| {
            let mut pane = Self {
                view: None,
                error: None,
                busy: false,
                open: None,
            };
            pane.act(DirectFamilyIntent::DirectFamily, cx);
            pane
        })
    }

    pub fn reload(&mut self, cx: &mut Context<Self>) {
        self.act(DirectFamilyIntent::DirectFamily, cx);
    }

    pub fn show(&mut self, view: DirectFamilyView, cx: &mut Context<Self>) {
        self.view = Some(view);
        self.error = None;
        cx.notify();
    }

    /// Un geste : la vue que le moteur rend, ou son refus en mots. « Qui regarde ? » se relit
    /// (la composition de la famille en change les tuiles).
    pub fn act(&mut self, intent: DirectFamilyIntent, cx: &mut Context<Self>) {
        self.busy = true;
        self.error = None;
        cx.notify();
        let client = engine::client(cx);
        cx.spawn(async move |pane, cx| {
            let done = client.ask(FamilyIntent::Direct(Box::new(intent))).await;
            pane.update(cx, |pane, cx| {
                pane.busy = false;
                match done {
                    Ok(answer) => {
                        if let Some(view) = view_of(answer) {
                            pane.view = Some(view);
                        }
                    }
                    Err(refused) => pane.error = Some(refusal_text(&refused.code)),
                }
                cx.notify();
            })
            .ok();
            cx.update(crate::profiles::offer::refresh);
        })
        .detach();
    }

    /// Un geste qui se CONFIRME (retirer, supprimer, quitter, dissoudre) : le dialogue du kit.
    pub(super) fn confirm(
        pane: WeakEntity<Self>,
        words: (String, String, String),
        intent: DirectFamilyIntent,
        cx: &mut App,
    ) {
        let spec = ConfirmSpec {
            title: words.0.into(),
            message: words.1.into(),
            confirm: words.2.into(),
            cancel: t!("familyWeb:cancel").into(),
            danger: true,
        };
        confirm_dialog(cx, spec, move |_, _, cx| {
            modal::close(cx);
            let intent = intent.clone();
            pane.update(cx, |pane, cx| pane.act(intent, cx)).ok();
        });
    }
}

/// « Mon code PIN » en direct : le code LOCAL du compte ouvert (`accounts/directSetPin`, qui le fait
/// suivre au profil chez Jellyfin) ; `key` : sa clé sur l'appareil (`serveur:compte`). Un refus
/// revient en mots.
pub(crate) async fn set_own_pin(
    client: Client,
    key: String,
    next: Option<String>,
    current: Option<String>,
) -> Result<(), String> {
    let failed = || t!("familyDirect:error.failed");
    let (server_id, user_id) = key.rsplit_once(':').ok_or_else(failed)?;
    let account = AccountRef {
        server_id: server_id.to_owned(),
        user_id: user_id.to_owned(),
    };
    let intent = DirectAccountsIntent::DirectSetPin { account, next, current };
    match client.ask(AccountsIntent::Direct(intent)).await {
        Ok(AccountsAnswer::Direct(DirectAccountsAnswer::DirectSetPin(state))) => match state.refusal {
            None => Ok(()),
            Some(ProfileRefusal::PinInvalid { attempts_left }) => Err(t!("familyTv:pin.wrong", count = attempts_left)),
            Some(_) => Err(failed()),
        },
        _ => Err(failed()),
    }
}
