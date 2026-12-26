//! Le MIROIR de « Qui regarde ? » (`launchState.ts`, `launchDecision.ts` : « décider SANS
//! ATTENDRE quand on le peut ») : la dernière réponse du serveur, gardée sur la machine par
//! serveur ET par compte (aucun secret : des noms, des couleurs, des drapeaux), relue à
//! l'ouverture pour montrer la question — ou l'app — tout de suite ; la vraie réponse est
//! redemandée en fond et la remplace. Le choix de CET appareil (« Ne plus proposer ») se relit,
//! lui, à chaque fois : il n'est jamais figé dans le miroir.

use serde_json::{Value, json};

use super::picker::PickerListing;
use super::picker_door::{PickerProfilesView, keys_of, personal_client};
use super::picker_launch::personal_picker_profile;
use super::picker_memory::at_opening;
use super::picker_tiles::tiles_of;
use super::profile_session::account_user_id_in;
use crate::context::CoreContext;
use crate::door::Refusal;

/// ⚠️ Clé traversée par une chaîne : jamais renommée. Pas celle du web (`tentacle_profile_launch`) :
/// la forme gardée n'est pas la même.
pub const PICKER_MIRROR_KEY: &str = "tentacle_profile_picker_mirror";

/// Garde la réponse du serveur (au mieux : un stockage plein n'arrête rien).
pub(super) async fn keep_listing(context: &CoreContext, server: &str, account: &str, listing: &Value) {
    let kept = json!({ "server": server, "accountId": account, "listing": listing });
    let _ = context.services.store.set(PICKER_MIRROR_KEY, &kept.to_string()).await;
}

/// La réponse gardée pour ce serveur et ce compte, mise en vue ; `None` : rien de gardé
/// (premier lancement, autre compte) — l'appelant demande alors au serveur.
pub async fn kept_profiles(context: &CoreContext) -> Result<Option<PickerProfilesView>, Refusal> {
    let keys = keys_of(context).await?;
    let client = personal_client(context, &keys)?;
    let (server, account) = (
        client.access().server_url.clone(),
        account_user_id_in(&keys).unwrap_or_default(),
    );
    let Some(listing) = listing_kept_for(context, &server, &account).await else {
        return Ok(None);
    };
    Ok(Some(view_of(context, &listing, &server, &account).await?))
}

/// La réponse gardée, telle quelle, si elle est bien de ce serveur et de ce compte.
async fn listing_kept_for(context: &CoreContext, server: &str, account: &str) -> Option<Value> {
    let raw = context.services.store.get(PICKER_MIRROR_KEY).await.ok().flatten()?;
    let mut kept: Value = serde_json::from_str(&raw).ok()?;
    let same = kept["server"].as_str() == Some(server) && kept["accountId"].as_str() == Some(account);
    same.then(|| kept["listing"].take())
}

/// La même, pour le serveur et le compte de la session (le premier lancement y lit « Reproposer »).
pub(super) async fn kept_listing(context: &CoreContext) -> Option<Value> {
    let keys = keys_of(context).await.ok()?;
    let client = personal_client(context, &keys).ok()?;
    let account = account_user_id_in(&keys).unwrap_or_default();
    listing_kept_for(context, &client.access().server_url, &account).await
}

/// Une réponse du serveur, mise en vue avec le choix de CET appareil.
pub(super) async fn view_of(
    context: &CoreContext,
    listing: &Value,
    server: &str,
    account: &str,
) -> Result<PickerProfilesView, Refusal> {
    let read: PickerListing = serde_json::from_value(listing.clone()).unwrap_or_default();
    let opening = at_opening(context, &read, server, account).await?;
    let now = context.now_ms();
    let mut tiles = tiles_of(listing, now);
    // La photo que CET appareil vient de poser prime une minute sur la liste du serveur, qui la
    // tient d'un cache de 30 s (`accounts::avatars::posted`).
    for tile in &mut tiles {
        if let Some(tag) = crate::accounts::avatars::posted_tag(context, &tile.user_id) {
            tile.image_tag = tag;
        }
    }
    // Les photos : chez le Jellyfin de la session (en direct ou par le relais du serveur).
    if let Ok(jellyfin) = context.jellyfin() {
        for tile in &mut tiles {
            tile.photo_url = super::picker_tiles::tile_photo_request(&tile.user_id, tile.image_tag.as_deref())
                .map(|(path, query)| jellyfin.url(&path, &query));
        }
    }
    Ok(PickerProfilesView {
        tiles,
        shows_at_launch: opening.shows,
        stay_initial: opening.stay,
        personal_profile_id: personal_picker_profile(&read).map(|profile| profile.user_id.clone()),
        current_profile_id: read.current_profile_id.clone(),
        launch_setting: opening.setting,
    })
}
