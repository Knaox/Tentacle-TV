//! OÙ « Qui regarde ? » lit ses profils : le serveur (avec le jeton PERSONNEL), sa dernière réponse
//! gardée sur l'appareil, ou les comptes de l'appareil en direct.

use super::super::picker_door::{PickerProfilesView, picker_profiles};
use super::super::picker_mirror::kept_profiles;
use super::super::rules::same_user_id;
use super::board::Listing;
use crate::accounts::ask_direct;
use crate::accounts::direct::{DirectAccountsIntent, DirectAccountsState};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::session::SessionMode;

/// Un serveur qui REFUSE de dire ses profils à cette session (un appareil jumelé : 403) ne laisse
/// aucun miroir : son refus se retient, par serveur et par compte, pour que l'app s'ouvre tout de
/// suite la fois suivante. ⚠️ Clé traversée par une chaîne : jamais renommée.
pub const LAUNCH_REFUSED_KEY: &str = "tentacle_profile_launch_refused";
/// Le code du moteur pour un 403 (`session/tentacle.rs`).
const FORBIDDEN: &str = "server_forbidden";

/// La session en cours est-elle celle d'un serveur Tentacle ? (Sans session : les comptes de l'appareil.)
pub(super) fn with_server(context: &CoreContext) -> bool {
    context.session.mode() == Some(SessionMode::Server)
}

pub(super) async fn device_accounts(context: &CoreContext) -> Result<DirectAccountsState, Refusal> {
    ask_direct(context, DirectAccountsIntent::DirectState).await
}

/// Les profils, relus maintenant.
pub(super) async fn read(context: &CoreContext) -> Result<Listing, Refusal> {
    if with_server(context) {
        let view = picker_profiles(context).await?;
        adopt_photo(context, &view).await;
        return Ok(Listing::of_server(&view));
    }
    Ok(Listing::of_device(&device_accounts(context).await?))
}

/// Pendant la séance d'un PROFIL, sa photo est celle que le serveur vient de dire : son jeton ne relit pas
/// son compte, et l'étiquette figée à l'ouverture resservait l'ancienne image. Sans photo : elle s'en va.
async fn adopt_photo(context: &CoreContext, view: &PickerProfilesView) {
    let Some(session) = context.session.current() else {
        return;
    };
    if !view
        .personal_profile_id
        .as_deref()
        .is_some_and(|id| !same_user_id(id, &session.user.id))
    {
        return;
    }
    let Some(tile) = view
        .tiles
        .iter()
        .find(|tile| same_user_id(&tile.user_id, &session.user.id))
    else {
        return;
    };
    let known = session
        .user
        .raw
        .get("PrimaryImageTag")
        .and_then(serde_json::Value::as_str);
    if known != tile.image_tag.as_deref() {
        let _ = crate::session::set_photo(context, tile.image_tag.as_deref()).await;
    }
}

/// La dernière réponse gardée de ce serveur pour ce compte ; rien en direct (ses comptes se lisent
/// déjà sans réseau).
pub(super) async fn kept(context: &CoreContext) -> Option<Listing> {
    if !with_server(context) {
        return None;
    }
    let view = kept_profiles(context).await.ok().flatten()?;
    Some(Listing::of_server(&view))
}

fn owner(context: &CoreContext) -> Option<String> {
    let view = context.session.current()?.view();
    Some(format!("{}|{}", view.server_url, view.user_id))
}

/// Ce serveur a-t-il refusé, au dernier lancement, de dire les profils de ce compte ?
pub(super) async fn refusal_known(context: &CoreContext) -> bool {
    let known = context.services.store.get(LAUNCH_REFUSED_KEY).await.ok().flatten();
    known.is_some() && known == owner(context)
}

/// Ce que la réponse du serveur change à la retenue ; `None` : rien. Seul un refus DÉFINITIF compte ;
/// une panne ne dit rien de la famille.
fn after(refused: Option<&Refusal>) -> Option<bool> {
    match refused {
        None => Some(false),
        Some(refusal) if refusal.0 == FORBIDDEN => Some(true),
        Some(_) => None,
    }
}

/// La réponse du serveur à la question de l'ouverture : son refus se retient, une liste l'efface.
pub(super) async fn heard(context: &CoreContext, refused: Option<&Refusal>) {
    let store = &context.services.store;
    match after(refused) {
        Some(true) if !refusal_known(context).await => {
            if let Some(owner) = owner(context) {
                let _ = store.set(LAUNCH_REFUSED_KEY, &owner).await;
            }
        }
        Some(false) if refusal_known(context).await => {
            let _ = store.remove(LAUNCH_REFUSED_KEY).await;
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_refusal_for_good_is_remembered() {
        assert_eq!(after(Some(&Refusal("server_forbidden"))), Some(true));
        // Une panne, un délai : la prochaine ouverture attend encore la vraie réponse.
        assert_eq!(after(Some(&Refusal("server_unavailable"))), None);
        assert_eq!(after(Some(&Refusal("timeout"))), None);
        assert_eq!(after(None), Some(false));
    }
}
