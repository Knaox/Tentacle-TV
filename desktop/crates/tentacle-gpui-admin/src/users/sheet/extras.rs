//! Les droits que TENTACLE garde pour un compte, à côté de sa politique Jellyfin : ceux de la
//! Famille (`/api/admin/family/accounts/:userId`, `family.creationRights`) et « Accès à Octave »
//! (`/api/admin/users/:userId/octave`, `octave.rights`). Lus une fois la fiche connue — et
//! seulement face à un serveur qui les déclare (la fiche du moteur le dit) —, écrits champ par
//! champ ; la réponse du serveur fait foi, un échec relit l'état réel.
use gpui::Context;
use serde_json::{Value, json};
use tentacle_client::{AdminAnswer, AdminCallMethod, AdminIntent};
use tentacle_gpui_kit::engine;

use super::UserSheet;

pub(super) enum Extra {
    /// Pas encore demandé (la fiche n'est pas lue).
    Idle,
    Loading,
    Ready {
        dto: Value,
        /// Une écriture est en cours : les réglages se figent.
        pending: bool,
        /// Le réglage dont la dernière écriture a échoué (`access`, `createFamily`…).
        failed: Option<String>,
    },
    Failed,
}

impl Extra {
    pub(super) fn dto(&self) -> Option<&Value> {
        match self {
            Self::Ready { dto, .. } => Some(dto),
            _ => None,
        }
    }

    pub(super) fn pending(&self) -> bool {
        matches!(self, Self::Ready { pending: true, .. })
    }

    pub(super) fn failed(&self, key: &str) -> bool {
        matches!(self, Self::Ready { failed: Some(failed), .. } if failed == key)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Family,
    Octave,
}

fn encode(id: &str) -> String {
    id.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').collect()
}

impl Kind {
    fn path(self, user_id: &str) -> String {
        match self {
            Self::Family => format!("/api/admin/family/accounts/{}", encode(user_id)),
            Self::Octave => format!("/api/admin/users/{}/octave", encode(user_id)),
        }
    }
}

impl UserSheet {
    fn extra_mut(&mut self, kind: Kind) -> &mut Extra {
        match kind {
            Kind::Family => &mut self.family,
            Kind::Octave => &mut self.octave,
        }
    }

    /// Lit ce qui ne l'est pas encore, une fois la fiche connue (appelé au rendu : sans effet ensuite).
    pub(super) fn load_extras(&mut self, cx: &mut Context<Self>) {
        let Some((family, octave)) = self
            .sheet
            .get()
            .filter(|view| view.rights.is_some())
            .map(|view| (view.family_rights, view.octave_rights))
        else {
            return;
        };
        for (kind, wanted) in [(Kind::Family, family), (Kind::Octave, octave)] {
            if wanted && matches!(self.extra_mut(kind), Extra::Idle) {
                self.read_extra(kind, cx);
            }
        }
    }

    pub(super) fn read_extra(&mut self, kind: Kind, cx: &mut Context<Self>) {
        *self.extra_mut(kind) = Extra::Loading;
        let intent = AdminIntent::Call {
            method: AdminCallMethod::Get,
            path: kind.path(&self.row.user.id),
            body: None,
        };
        let client = engine::client(cx);
        cx.spawn(async move |sheet, cx| {
            let answer = client.ask(intent).await;
            let _ = sheet.update(cx, |sheet, cx| {
                *sheet.extra_mut(kind) = match answer {
                    Ok(AdminAnswer::Call(dto)) if dto.is_object() => Extra::Ready {
                        dto,
                        pending: false,
                        failed: None,
                    },
                    _ => Extra::Failed,
                };
                cx.notify();
            });
        })
        .detach();
    }

    /// Écrit UN réglage (`key`) ; la réponse remplace l'état, un échec le dit sous le réglage et
    /// relit l'état réel.
    pub(super) fn write_extra(&mut self, kind: Kind, key: &'static str, value: Value, cx: &mut Context<Self>) {
        let Extra::Ready { pending, failed, .. } = self.extra_mut(kind) else {
            return;
        };
        if *pending {
            return;
        }
        *pending = true;
        *failed = None;
        let intent = AdminIntent::Call {
            method: AdminCallMethod::Put,
            path: kind.path(&self.row.user.id),
            body: Some(json!({ key: value })),
        };
        let client = engine::client(cx);
        cx.spawn(async move |sheet, cx| {
            let answer = client.ask(intent).await;
            let _ = sheet.update(cx, |sheet, cx| {
                match answer {
                    Ok(AdminAnswer::Call(dto)) if dto.is_object() => {
                        *sheet.extra_mut(kind) = Extra::Ready {
                            dto,
                            pending: false,
                            failed: None,
                        };
                    }
                    _ => {
                        if let Extra::Ready { pending, failed, .. } = sheet.extra_mut(kind) {
                            *pending = false;
                            *failed = Some(key.to_owned());
                        }
                    }
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
}
