//! Après chaque geste, la COPIE de la famille gagne le lien de chaque personne
//! dont l'appareil tient le jeton (`tentacle.family-link`, écrit par SON
//! jeton) : ses propres appareils, où le propriétaire n'est peut-être pas
//! connecté, voient la composition à jour. Au mieux : une personne absente
//! d'ici garde sa copie jusqu'au prochain geste fait près d'elle.

use super::document::{FAMILY_LINK_DOCUMENT, FamilyDocument};
use super::remote::Speaker;
use crate::accounts::direct::{DEVICE_ACCOUNTS_KEY, read_device_accounts};
use crate::context::CoreContext;
use crate::family::contract::FamilyProfileKind;
use crate::family::rules::same_user_id;

pub(super) async fn spread_links(context: &CoreContext, document: &FamilyDocument) {
    let Ok(raw) = context.services.store.get(DEVICE_ACCOUNTS_KEY).await else {
        return;
    };
    let accounts = read_device_accounts(raw.as_deref());
    for (kind, person) in document.people() {
        if kind == FamilyProfileKind::Owner {
            continue;
        }
        let here = accounts.accounts.iter().find(|account| {
            account.signed_in
                && same_user_id(&account.server_id, &document.server_id)
                && same_user_id(&account.user_id, &person.user_id)
        });
        let Some(account) = here else { continue };
        let Ok(Some(speaker)) = Speaker::of(context, account).await else {
            continue;
        };
        if let Ok(link) = serde_json::to_value(document.link_for(kind, person.since)) {
            let _ = speaker.write(None, FAMILY_LINK_DOCUMENT, Some(&link)).await;
        }
    }
}
