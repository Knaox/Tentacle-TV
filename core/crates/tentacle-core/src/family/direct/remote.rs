//! Lire et écrire un document de la Famille chez Jellyfin, AU NOM d'un compte
//! précis de l'appareil — dans ses préférences (`userId` = lui), ou dans celles
//! d'un autre quand ce compte est administrateur de Jellyfin (Jellyfin refuse
//! les préférences d'un autre à tout compte ordinaire : 403).
//!
//! Même rangement que les préférences du compte (`accounts::direct::jellyfin_prefs`) :
//! `DisplayPreferences/tentacle`, client `tentacle`, `CustomPrefs["tentacle.<nom>"]`.
//! ⚠️ Écrire remplace tout le rangement : on écrit TOUJOURS à partir de ce
//! qu'on vient de lire, en ne changeant qu'un document.

use serde_json::Value;

use crate::accounts::direct::{DeviceAccount, account_client, account_drawer, read_account_pref, write_account_doc};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::jellyfin::{JellyfinClient, JellyfinError};

/// Un compte de l'appareil, prêt à parler à Jellyfin.
pub(super) struct Speaker {
    pub account: DeviceAccount,
    pub client: JellyfinClient,
}

impl Speaker {
    /// Le client d'un compte de l'appareil, s'il en a le jeton.
    pub async fn of(context: &CoreContext, account: &DeviceAccount) -> Result<Option<Self>, Refusal> {
        Ok(account_client(context, account).await?.map(|client| Self {
            account: account.clone(),
            client,
        }))
    }

    /// Le rangement de `owner` (le sien par défaut), tel que Jellyfin le rend.
    pub async fn drawer(&self, owner: Option<&str>) -> Result<Value, JellyfinError> {
        account_drawer(&self.client, owner.unwrap_or(&self.account.user_id)).await
    }

    /// Un document du rangement de `owner`.
    pub async fn read(&self, owner: Option<&str>, name: &str) -> Result<Option<Value>, JellyfinError> {
        Ok(read_account_pref(&self.drawer(owner).await?, name))
    }

    /// Écrit (ou retire, `None`) UN document dans le rangement de `owner`.
    pub async fn write(&self, owner: Option<&str>, name: &str, value: Option<&Value>) -> Result<(), JellyfinError> {
        write_account_doc(&self.client, owner.unwrap_or(&self.account.user_id), name, value).await
    }
}

/// Un refus de Jellyfin dit en code de la Famille : injoignable, ou refusé.
pub(super) fn family_refusal(error: JellyfinError) -> Refusal {
    match error {
        JellyfinError::Transport(_) | JellyfinError::Unavailable(_) => Refusal("family.jellyfin_unavailable"),
        _ => Refusal("family.jellyfin_refused"),
    }
}
