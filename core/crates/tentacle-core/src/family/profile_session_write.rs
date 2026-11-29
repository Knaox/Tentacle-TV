//! La session de profil — ses ÉCRITURES : entrer dans le profil d'un autre,
//! revenir au compte, tout oublier. Pendant de la moitié « écriture » de
//! `profileSessionStore.ts` ; chaque texte écrit est celui de `JSON.stringify`,
//! à l'octet près.

use serde_json::Value;

use super::profile_session::{
    ACCOUNT_SESSION_KEY, DEVICE_ID_KEY, KeyWrite, PROFILE_SESSION_KEY, ProfileGrant, ProfileMarkerState, SessionKeys,
    TOKEN_KEY, USER_KEY, profile_marker_in, read_stash, remove, set,
};

fn text(value: &str) -> String {
    Value::String(value.to_owned()).to_string()
}

fn text_or_null(value: Option<&str>) -> String {
    value.map_or_else(|| "null".to_owned(), text)
}

/// Le `tentacle_user` d'une session de profil : ce que l'application lit d'un
/// compte, jamais administrateur.
pub fn profile_user_record(grant: &ProfileGrant) -> String {
    let name = if grant.user.name.is_empty() {
        &grant.profile.name
    } else {
        &grant.user.name
    };
    let image = grant.profile.image_tag.as_deref().filter(|tag| !tag.is_empty());
    let image = image
        .map(|tag| format!("\"PrimaryImageTag\":{},", text(tag)))
        .unwrap_or_default();
    format!(
        "{{\"Id\":{},\"Name\":{},{image}\"Policy\":{{\"IsAdministrator\":false}}}}",
        text(&grant.user.id),
        text(name)
    )
}

/// Entre dans le profil d'un autre. Depuis la session personnelle (ou une
/// marque restée d'une session passée), la session ACTIVE est mise de côté ;
/// depuis un autre profil, la réserve ne bouge pas. Rien si rien ne peut être
/// mis de côté. `escrowed` : le serveur garde le jeton du compte (le web).
pub fn enter_profile(keys: &SessionKeys, grant: &ProfileGrant, escrowed: bool) -> Option<Vec<KeyWrite>> {
    let mut writes = Vec::new();
    match profile_marker_in(keys).state {
        ProfileMarkerState::None | ProfileMarkerState::Stale => {
            let token = keys.token.as_deref().filter(|token| !token.is_empty());
            let user = keys.user.as_deref().filter(|user| !user.is_empty())?;
            if token.is_none() && !escrowed {
                return None;
            }
            let device_id = text_or_null(keys.device_id.as_deref());
            // Le web : le serveur a mis le jeton en réserve, la page n'en garde aucune copie.
            let stash = if escrowed {
                format!(
                    "{{\"token\":null,\"user\":{},\"deviceId\":{device_id},\"held\":\"server\"}}",
                    text(user)
                )
            } else {
                format!(
                    "{{\"token\":{},\"user\":{},\"deviceId\":{device_id}}}",
                    text_or_null(token),
                    text(user)
                )
            };
            writes.push(set(ACCOUNT_SESSION_KEY, stash));
        }
        _ => {
            read_stash(keys)?;
        }
    }
    writes.push(set(TOKEN_KEY, grant.token.clone()));
    writes.push(set(USER_KEY, profile_user_record(grant)));
    writes.push(set(PROFILE_SESSION_KEY, serde_json::to_string(&grant.profile).ok()?));
    // L'identité de l'ancienne session ne vaut pas pour ce jeton.
    writes.push(remove(DEVICE_ID_KEY));
    Some(writes)
}

/// Revient à la session personnelle mise de côté. Rien sans réserve. Une
/// réserve du serveur (le web) exige le jeton qu'il vient de rendre.
pub fn return_to_account(keys: &SessionKeys, restored_token: Option<&str>) -> Option<Vec<KeyWrite>> {
    let stash = read_stash(keys)?;
    let token = stash
        .token
        .as_deref()
        .or(restored_token)
        .filter(|token| !token.is_empty())?;
    let device = stash.device_id.filter(|id| !id.is_empty());
    Some(vec![
        set(TOKEN_KEY, token.to_owned()),
        set(USER_KEY, stash.user),
        device.map_or_else(|| remove(DEVICE_ID_KEY), |id| set(DEVICE_ID_KEY, id)),
        remove(PROFILE_SESSION_KEY),
        remove(ACCOUNT_SESSION_KEY),
    ])
}

/// La session de profil oubliée (déconnexion, changement de serveur) : sans trace.
pub fn forget_profile_session() -> Vec<KeyWrite> {
    vec![remove(PROFILE_SESSION_KEY), remove(ACCOUNT_SESSION_KEY)]
}
