//! Le code PIN d'un profil SUIT le profil d'un appareil à l'autre, sans
//! serveur — « le même comportement qu'avec un serveur » (décision du 12/11) :
//! son empreinte (scrypt salé, jamais le code) vit dans les préférences
//! Jellyfin DU PROFIL, document `tentacle.pin`, écrit et lu par SON jeton.
//! L'appareil en garde une copie pour vérifier hors ligne (`LocalPin`), et
//! compte ses essais lui-même (aucun compteur commun sans serveur).
//!
//! Le plus récent l'emporte : chaque état (posé, changé, retiré) porte sa date
//! (`setAt`). Jellyfin muet, ou qui refuse de garder : la copie de l'appareil
//! reste la vérité ici, sans erreur.
//!
//! ⚠️ Un administrateur de Jellyfin lit cette empreinte ; un code à 4 chiffres
//! se retrouve hors ligne en quelques secondes : c'est un rideau pour un
//! appareil PARTAGÉ (`docs/FAMILLE-DIRECT.md`, « Sécurité »).

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::account_client::{account_client, account_drawer, write_account_doc};
use super::jellyfin_prefs::read_account_pref;
use super::model::{DeviceAccount, DeviceAccounts, LocalPin};
use crate::context::CoreContext;

/// Le nom du document (`CustomPrefs["tentacle.pin"]`). Il ne se renomme jamais.
pub const PROFILE_PIN_DOCUMENT: &str = "pin";

/// Ce que Jellyfin garde du code d'un profil.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PinRecord {
    pub v: u32,
    /// L'empreinte ; rien : le profil n'a pas (plus) de code.
    pub verifier: Option<String>,
    pub set_at: i64,
}

/// Ce que la comparaison décide pour un compte.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PinSync {
    /// Les deux disent la même chose.
    Same,
    /// Jellyfin est plus récent : l'appareil prend son état.
    Adopted,
    /// L'appareil est plus récent : à écrire chez Jellyfin.
    Push(PinRecord),
}

pub fn read_pin_record(raw: Option<&Value>) -> Option<PinRecord> {
    let record: PinRecord = serde_json::from_value(raw?.clone()).ok()?;
    (record.v == 1).then_some(record)
}

/// L'état de l'appareil pour ce compte, tel qu'il s'écrit chez Jellyfin.
pub fn local_record(account: &DeviceAccount) -> Option<PinRecord> {
    account.pin_set_at.map(|set_at| PinRecord {
        v: 1,
        verifier: account.pin.as_ref().map(|pin| pin.verifier.clone()),
        set_at,
    })
}

/// Règle PURE : la plus récente des deux versions l'emporte. Adopter un code
/// identique garde les essais ratés de l'appareil ; un code changé les efface.
pub fn reconcile(account: &mut DeviceAccount, remote: Option<&PinRecord>) -> PinSync {
    let local_at = account.pin_set_at.unwrap_or(i64::MIN);
    match remote {
        Some(remote) if remote.set_at > local_at => {
            let same_code = account.pin.as_ref().map(|pin| &pin.verifier) == remote.verifier.as_ref();
            if !same_code {
                account.pin = remote.verifier.clone().map(|verifier| LocalPin {
                    verifier,
                    attempts: None,
                });
            }
            account.pin_set_at = Some(remote.set_at);
            PinSync::Adopted
        }
        Some(remote) if remote.set_at == local_at => PinSync::Same,
        _ => local_record(account).map_or(PinSync::Same, PinSync::Push),
    }
}

/// Écrit chez Jellyfin l'état du code de ce compte, par SON jeton. Au mieux :
/// sans jeton ici, ou Jellyfin muet, la copie de l'appareil fait foi jusqu'à la
/// prochaine synchronisation.
pub async fn push_pin(context: &CoreContext, account: &DeviceAccount) {
    let Some(record) = local_record(account) else { return };
    let Ok(Some(client)) = account_client(context, account).await else {
        return;
    };
    if let Ok(value) = serde_json::to_value(&record) {
        let _ = write_account_doc(&client, &account.user_id, PROFILE_PIN_DOCUMENT, Some(&value)).await;
    }
}

/// Relit chez Jellyfin le code de chaque compte connecté de l'appareil, et
/// réconcilie. Rend vrai si le document des comptes a changé.
pub async fn pull_pins(context: &CoreContext, accounts: &mut DeviceAccounts) -> bool {
    let mut changed = false;
    for index in 0..accounts.accounts.len() {
        let account = accounts.accounts[index].clone();
        let Ok(Some(client)) = account_client(context, &account).await else {
            continue;
        };
        let Ok(drawer) = account_drawer(&client, &account.user_id).await else {
            continue;
        };
        let remote = read_pin_record(read_account_pref(&drawer, PROFILE_PIN_DOCUMENT).as_ref());
        let mut next = account.clone();
        match reconcile(&mut next, remote.as_ref()) {
            PinSync::Same => {}
            PinSync::Adopted => {
                changed |= next != account;
                accounts.accounts[index] = next;
            }
            PinSync::Push(record) => {
                if let Ok(value) = serde_json::to_value(&record) {
                    let _ = write_account_doc(&client, &account.user_id, PROFILE_PIN_DOCUMENT, Some(&value)).await;
                }
            }
        }
    }
    changed
}
