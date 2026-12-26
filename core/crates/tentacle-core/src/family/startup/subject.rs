//! À QUI le démarrage parle : le profil de la session, ce que l'appareil retient de lui, sa photo.

use serde_json::Value;

use super::super::profile_session::profile_marker_in;
use super::super::who::offer_here;
use super::first_run::{Covered, first_run_key};
use crate::accounts::avatars::{
    AVATAR_INVITE_SEEN_KEY, AvatarInviteContext, AvatarsIntent, MOBILE_AVATAR_INVITE_ROUND, handle_avatars,
    parse_invited_subjects, should_invite_to_avatars,
};
use crate::context::CoreContext;
use crate::session::SessionMode;

/// Le profil de la session, vu par ce qui lui parle au démarrage.
pub(super) struct Subject {
    pub(super) id: String,
    pub(super) key: String,
    /// La séance d'un profil, pas du compte de l'appareil.
    pub(super) profile: bool,
    pub(super) direct: bool,
}

pub(super) async fn subject(context: &CoreContext) -> Option<Subject> {
    let view = context.session.current()?.view();
    let keys = super::super::picker_door::keys_of(context).await.ok()?;
    Some(Subject {
        key: first_run_key(&view.server_url, &view.user_id),
        profile: profile_marker_in(&keys).profile.is_some(),
        direct: view.mode == SessionMode::Direct,
        id: view.user_id,
    })
}

pub(super) async fn list(context: &CoreContext, key: &'static str) -> Vec<String> {
    parse_invited_subjects(context.services.store.get(key).await.ok().flatten().as_deref())
}

pub(super) async fn keep(context: &CoreContext, key: &'static str, list: Vec<String>) {
    // Un stockage plein n'arrête rien : la question reviendra.
    let _ = context.services.store.set(key, &Value::from(list).to_string()).await;
}

/// A-t-il une photo ? `None` : Jellyfin n'a pas répondu.
async fn has_photo(context: &CoreContext, subject: &Subject) -> Option<bool> {
    if subject.profile {
        // Un jeton de profil ne relit pas son compte : « Qui regarde ? » le dit.
        return offer_here(context)
            .await
            .ok()?
            .face
            .map(|face| face.photo_url.is_some());
    }
    let me: Value = context.jellyfin().ok()?.get("/Users/Me", &[]).await.ok()?;
    Some(
        me.get("PrimaryImageTag")
            .and_then(Value::as_str)
            .is_some_and(|tag| !tag.is_empty()),
    )
}

/// L'invitation à choisir un personnage est-elle due pour ce profil ?
pub(super) async fn photo_due(context: &CoreContext, subject: &Subject) -> bool {
    if context.read_state(|covered: &Covered| covered.photo) || crate::connectivity::offline_now(context) {
        return false;
    }
    // Le tour du mobile : un appareil qui avait vu l'ancienne invitation la reçoit une fois de plus.
    let round = AvatarsIntent::AvatarInviteRound {
        round: MOBILE_AVATAR_INVITE_ROUND,
    };
    let _ = handle_avatars(context, round).await;
    let has_photo = has_photo(context, subject).await;
    should_invite_to_avatars(&AvatarInviteContext {
        eligible: true,
        subject_id: Some(subject.id.clone()),
        can_change_photo: !subject.profile || context.capabilities.server_has("avatars.devicePhoto"),
        online: true,
        has_photo,
        busy: false,
        invited: list(context, AVATAR_INVITE_SEEN_KEY).await,
    })
}
