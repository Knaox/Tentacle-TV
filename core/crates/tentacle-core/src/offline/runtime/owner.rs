//! À QUI appartient le hors ligne, lu dans le stockage de l'app : au compte
//! avec lequel l'appareil s'est connecté — jamais au profil ouvert par « Qui
//! regarde ? » (règle du 21/10, `rights/offline_owner.rs`).
//!
//! Pendant un profil, la session du cœur est celle du PROFIL (son jeton ne
//! garde rien : le serveur lui refuse le hors ligne). Le moteur continue donc
//! au nom du COMPTE, avec le jeton que l'app a mis de côté
//! (`tentacle_account_session`) — c'est `offlineOwnerOf` du moteur d'avant.
//!
//! ⚠️ Ces clés traversent : mêmes noms, mêmes formats qu'aujourd'hui.

use crate::context::CoreContext;
use crate::offline::rights::{
    OFFLINE_ACCOUNT_SESSION_KEY, OFFLINE_PROFILE_SESSION_KEY, OFFLINE_TOKEN_KEY, OFFLINE_USER_KEY,
    OfflineSessionStorage, is_profile_session_in, offline_owner_of,
};
use crate::offline::state::OfflineOwnership;

/// Lit à qui appartient le hors ligne, maintenant. Un stockage qui ne répond
/// pas vaut une clé absente : sans marque de profil, c'est la session.
pub(super) async fn read(context: &CoreContext) -> OfflineOwnership {
    let store = &context.services.store;
    let profile_session = store.get(OFFLINE_PROFILE_SESSION_KEY).await.ok().flatten();
    // Pas de marque : la session personnelle, sans rien lire de plus.
    if profile_session.is_none() {
        return OfflineOwnership::Session;
    }
    let storage = OfflineSessionStorage {
        token: store.get(OFFLINE_TOKEN_KEY).await.ok().flatten(),
        user: store.get(OFFLINE_USER_KEY).await.ok().flatten(),
        profile_session,
        account_session: store.get(OFFLINE_ACCOUNT_SESSION_KEY).await.ok().flatten(),
    };
    // Une marque périmée ou illisible n'est pas un profil ouvert.
    if !is_profile_session_in(&storage) {
        return OfflineOwnership::Session;
    }
    match offline_owner_of(&storage) {
        Some(owner) => OfflineOwnership::Account(owner),
        None => OfflineOwnership::Nobody,
    }
}
