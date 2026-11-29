//! Ce que la porte rend de la séance en direct (`watchTogether.syncplay*`).

use super::super::lobby;
use super::super::{WatchTogetherAnswer as A, WatchTogetherIntent as I};
use super::{session, state};
use crate::context::CoreContext;
use crate::door::Refusal;

/// Rend la réponse d'un geste de séance en direct ; `Err(intention)` : elle n'est pas à ce canal.
pub async fn handle(context: &CoreContext, intent: I) -> Result<Result<A, Refusal>, I> {
    Ok(match intent {
        I::SyncplayGroups => session::groups(context).await.map(A::SyncplayGroups),
        I::SyncplayCreate { group_name } => session::create(context, &group_name).await.map(|()| A::SyncplayCreate),
        I::SyncplayJoin { group_id } => session::join(context, &group_id).await.map(|()| A::SyncplayJoin),
        I::SyncplayLeave => session::leave(context).await.map(|()| A::SyncplayLeave),
        I::SyncplayRoom => Ok(A::SyncplayRoom(state::room(context).map(Box::new))),
        I::SyncplayLobby => lobby::lobby(context)
            .await
            .map(|model| A::SyncplayLobby(Box::new(model))),
        I::SyncplaySetItem {
            item_id,
            start_position_ticks,
        } => lobby::set_item(context, &item_id, start_position_ticks)
            .await
            .map(|()| A::SyncplaySetItem),
        I::SyncplayStart { group_name, item_id } => lobby::start(context, &group_name, &item_id)
            .await
            .map(|()| A::SyncplayStart),
        other => return Err(other),
    })
}
