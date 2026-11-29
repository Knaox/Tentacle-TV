//! Le PARTAGE d'une playlist, tel que le menu d'une collection le propose —
//! `useMusicPlaylistShareAvailable` et `useMusicPlaylistMembersAvailable`
//! (api-client) : le lien public (`music.playlistShare`, et le droit « Partage
//! public » du compte : `mayShow(abilities, "publicSharing")` ET `/api/share/access`
//! quand le serveur le gouverne) ; les membres (`music.playlistMembers`). Le
//! cœur lit tout ; l'écran ne reçoit que deux oui ou non.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::community::share::access;
use crate::context::CoreContext;
use crate::host::HttpMethod;
use crate::octave::features::FEATURES;
use crate::session::SessionMode;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct PlaylistSharingTold {
    /// « Partager » (le lien public d'une playlist) se propose.
    pub share_link: bool,
    /// « Partager avec… » et « Personnes » se proposent.
    pub members: bool,
}

fn feature(context: &CoreContext, key: &str) -> bool {
    FEATURES
        .iter()
        .find(|feature| feature.key == key)
        .is_some_and(|feature| context.capabilities.provider_of(feature, context).is_some())
}

/// `mayShow(useAccountAbilities(), "publicSharing")` : un serveur d'avant `account.abilities` : oui ;
/// pas de réponse : non (rien ne se montre avant que le serveur l'ait dit).
async fn public_sharing_ability(context: &CoreContext) -> bool {
    if !context.capabilities.server_has("account.abilities") {
        return true;
    }
    let Ok(server) = context.tentacle() else {
        return false;
    };
    let request = server.request(HttpMethod::Get, "/api/account/abilities", &[]);
    match context.host.http.send(request).await {
        Ok(response) if response.is_success() => serde_json::from_slice::<Value>(&response.body)
            .ok()
            .and_then(|answer| answer.get("publicSharing").and_then(Value::as_bool))
            .unwrap_or(false),
        _ => false,
    }
}

pub async fn playlist_sharing(context: &CoreContext) -> PlaylistSharingTold {
    let with_server = context.session.mode() == Some(SessionMode::Server);
    if !with_server || !context.capabilities.settled() {
        return PlaylistSharingTold::default();
    }
    let members = feature(context, "octave.playlistMembers");
    let share_link = feature(context, "octave.playlistShare")
        && public_sharing_ability(context).await
        && access(context).await.unwrap_or(false);
    PlaylistSharingTold { share_link, members }
}
