//! « Déjumeler cet appareil » sans serveur Tentacle : TOUT oublier, dans le bon
//! ordre. D'abord ce qui reste sur l'appareil — les secrets du coffre, le
//! document des comptes, la session ouverte — puis seulement l'adieu aux
//! Jellyfin (chaque jeton meurt chez lui), sans plus RIEN écrire : un adieu qui
//! traîne ou qui échoue ne ressuscite aucun compte (S-15, audit du 14/11 — la
//! boucle d'oublis serveur par serveur réécrivait le document après la purge).

use super::model::{DEVICE_ACCOUNTS_KEY, DeviceAccount, DeviceAccounts};
use super::session_link::{AccountSecret, drop_secret, farewell, read_secret, release};
use crate::context::CoreContext;
use crate::door::Refusal;

pub(super) async fn forget_all(context: &CoreContext, accounts: DeviceAccounts) -> Result<DeviceAccounts, Refusal> {
    // Les secrets se lisent tant que le document les désigne encore.
    let mut farewells: Vec<(DeviceAccount, AccountSecret)> = Vec::new();
    for account in &accounts.accounts {
        if let Ok(Some(secret)) = read_secret(context, &account.reference()).await {
            farewells.push((account.clone(), secret));
        }
    }
    // 1. L'appareil : le coffre (au mieux : un secret illisible ne retient pas les autres), le document, la session.
    for account in &accounts.accounts {
        let _ = drop_secret(context, &account.reference()).await;
    }
    context
        .services
        .store
        .remove(DEVICE_ACCOUNTS_KEY)
        .await
        .map_err(|error| Refusal(error.code()))?;
    release(context).await?;
    // 2. Les Jellyfin, sans plus rien écrire : chaque adieu est borné, aucun n'est attendu pour oublier.
    for (account, secret) in farewells {
        farewell(context, &account, &secret).await;
    }
    Ok(DeviceAccounts::default())
}
