//! Le SALON en direct (SyncPlay) — l'écran pour créer, voir et rejoindre un
//! groupe sans serveur Tentacle, sur le mobile, la TV et le bureau. Le cœur
//! rend le modèle (`syncplayLobby`) ; les gestes sont ceux de `direct::session`
//! plus le lancement d'un titre pour le groupe (`syncplaySetItem`).

pub mod model;
#[cfg(test)]
mod tests;

use serde_json::{Value, json};

use super::direct::channel::REFUSAL_UNAVAILABLE;
use super::direct::{session, state};
use super::presentation::{WtAccess, access_from_sync_play, may_create};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::jellyfin::JellyfinRequest;
use crate::session::SessionMode;
use model::{Lobby, lobby_of};

/// Le compte n'a pas le droit de lancer un titre pour un groupe.
pub const REFUSAL_NOT_ALLOWED: &str = "wt_not_allowed";
/// L'appareil n'est dans aucun groupe.
pub const REFUSAL_NO_GROUP: &str = "wt_no_group";

/// Le dernier accès lu, gardé pour la vue de la séance (qui se dit sans attendre le réseau).
#[derive(Default)]
struct KnownAccess(Option<WtAccess>);

/// L'accès du compte à SyncPlay, lu dans SA politique (`/Users/Me`). Illisible : le plus fermé.
pub async fn access(context: &CoreContext) -> Result<WtAccess, Refusal> {
    let me: Value = context.jellyfin()?.get("/Users/Me", &[]).await?;
    let access = access_from_sync_play(&me["Policy"]["SyncPlayAccess"]);
    context.with_state(|known: &mut KnownAccess| known.0 = Some(access));
    Ok(access)
}

/// L'accès lu en dernier ; `None` s'il ne l'a jamais été.
pub fn known_access(context: &CoreContext) -> Option<WtAccess> {
    context.read_state(|known: &KnownAccess| known.0)
}

/// Un autre compte : son accès n'est pas celui du précédent.
pub(super) fn forget_access(context: &CoreContext) {
    context.with_state(|known: &mut KnownAccess| known.0 = None);
}

/// Le salon n'existe qu'en session DIRECTE : avec un serveur Tentacle, c'est son canal qui tient la séance.
fn direct_only(context: &CoreContext) -> Result<(), Refusal> {
    match context.session.mode() {
        Some(SessionMode::Direct) => Ok(()),
        _ => Err(Refusal(REFUSAL_UNAVAILABLE)),
    }
}

/// Le salon : l'accès du compte, les groupes du Jellyfin, la salle de l'appareil.
pub async fn lobby(context: &CoreContext) -> Result<Lobby, Refusal> {
    direct_only(context)?;
    let access = access(context).await?;
    let groups = if access == WtAccess::None {
        Vec::new()
    } else {
        // Les groupes porteurs d'invitation ne sont pas des groupes à rejoindre.
        super::direct::invites::inbox::without_carriers(session::groups(context).await?)
    };
    Ok(lobby_of(access, groups, state::room(context)))
}

/// Lance `item_id` pour tout le groupe de l'appareil (la file de SyncPlay devient ce titre).
pub async fn set_item(context: &CoreContext, item_id: &str, start_position_ticks: Option<f64>) -> Result<(), Refusal> {
    direct_only(context)?;
    if state::room(context).is_none() {
        return Err(Refusal(REFUSAL_NO_GROUP));
    }
    if !may_create(access(context).await?) {
        return Err(Refusal(REFUSAL_NOT_ALLOWED));
    }
    let body = json!({
        "PlayingQueue": [item_id],
        "PlayingItemPosition": 0,
        "StartPositionTicks": start_position_ticks.unwrap_or(0.0).max(0.0) as i64,
    });
    context
        .jellyfin()?
        .execute(JellyfinRequest::post("/SyncPlay/SetNewQueue").json(&body))
        .await?;
    Ok(())
}

/// « Regarder ensemble » d'une fiche : crée un groupe à ce nom et y lance le titre.
pub async fn start(context: &CoreContext, group_name: &str, item_id: &str) -> Result<(), Refusal> {
    direct_only(context)?;
    if !may_create(access(context).await?) {
        return Err(Refusal(REFUSAL_NOT_ALLOWED));
    }
    if state::room(context).is_none() {
        session::create(context, group_name).await?;
        // La salle arrive par la socket (`GroupJoined`) : Jellyfin a déjà mis l'appareil dans le
        // groupe quand `/SyncPlay/New` répond, la file peut donc partir sans l'attendre.
    }
    let body = json!({ "PlayingQueue": [item_id], "PlayingItemPosition": 0, "StartPositionTicks": 0 });
    context
        .jellyfin()?
        .execute(JellyfinRequest::post("/SyncPlay/SetNewQueue").json(&body))
        .await?;
    Ok(())
}
