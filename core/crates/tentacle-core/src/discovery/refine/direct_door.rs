//! « Affiner » en direct : ce que la porte lit et écrit chez Jellyfin, avec le jeton du compte
//! (les règles : `direct`). Toutes les requêtes sont permises à un compte ordinaire.

use serde_json::{Value, json};

use super::deck::SwipeVerdict;
use super::direct::{direct_deck, direct_details, read_verdicts, tally, with_verdict};
use crate::accounts::prefs::{PrefDocument, read_pref_document, write_pref_document};
use crate::context::CoreContext;
use crate::discovery::reco_dismiss::{
    DISMISSED_DOCUMENT, RecoFeedbackAction, dismissed_keys, read_dismissed, send_feedback,
};
use crate::door::Refusal;
use crate::jellyfin::JellyfinRequest;
use crate::jellyfin::models::MediaItem;
use crate::library::live::gesture::tell_gesture;
use crate::library::remote::account::UserDataToggle;

/// Les verdicts d'« Affiner » du compte (direct seulement : le serveur garde les siens).
pub const VERDICTS_DOCUMENT: PrefDocument = PrefDocument {
    name: "refine-verdicts",
    server_path: "/api/swipe",
};

/// Les titres lus pour tirer un lot : assez pour qu'il en reste une fois les jugés écartés.
const DRAW: &str = "120";

#[derive(serde::Serialize, serde::Deserialize)]
struct ItemsEnvelope {
    #[serde(rename = "Items", default)]
    items: Vec<MediaItem>,
}

fn user_id(context: &CoreContext) -> Result<String, Refusal> {
    context.session.user_id().ok_or(Refusal("no_session"))
}

async fn verdicts(context: &CoreContext) -> Result<Vec<(String, SwipeVerdict)>, Refusal> {
    Ok(read_verdicts(
        read_pref_document(context, &VERDICTS_DOCUMENT).await?.as_ref(),
    ))
}

/// Un lot (`SwipeDeckResponse`) tiré de la bibliothèque.
pub async fn deck(context: &CoreContext, exclude: &[String], limit: usize) -> Result<Value, Refusal> {
    let jellyfin = context.jellyfin()?;
    let user = user_id(context)?;
    let query = [
        ("Recursive", "true"),
        ("IncludeItemTypes", "Movie,Series"),
        ("Filters", "IsUnplayed"),
        ("SortBy", "Random"),
        ("Limit", DRAW),
        ("Fields", "ProviderIds,Genres"),
        ("EnableImages", "false"),
        ("EnableUserData", "true"),
        ("EnableTotalRecordCount", "false"),
    ];
    let envelope: ItemsEnvelope = jellyfin.get(&format!("/Users/{user}/Items"), &query).await?;
    let judged = verdicts(context).await?;
    let dismissed = dismissed_keys(context).await;
    let cards = direct_deck(&envelope.items, &judged, &dismissed, exclude, limit);
    // Jamais « pas de clé TMDB » en direct (F-22) : aucune clé n'est en cause — les métadonnées sont
    // celles de Jellyfin. `libraryOnly` dit ce qui est vrai : la pile ne sort pas de la bibliothèque.
    Ok(json!({ "cards": cards, "tmdbConfigured": true, "libraryOnly": true, "counts": tally(&judged) }))
}

async fn favorite(context: &CoreContext, item_id: Option<&str>, on: bool) -> Result<(), Refusal> {
    let Some(item_id) = item_id.filter(|id| !id.is_empty()) else {
        return Ok(());
    };
    let user = user_id(context)?;
    let path = format!("/Users/{user}/FavoriteItems/{item_id}");
    let request = if on {
        JellyfinRequest::post(path)
    } else {
        JellyfinRequest::delete(path)
    };
    context.jellyfin()?.send(request).await?;
    // « Mes favoris » de l'accueil se relit (C-27).
    tell_gesture(context, &user, UserDataToggle::Favorite);
    Ok(())
}

/// « Ne plus me proposer » retiré (l'annulation d'un « pas pour moi »).
async fn forget_dismissed(context: &CoreContext, key: &str) -> Result<(), Refusal> {
    let stored = read_pref_document(context, &DISMISSED_DOCUMENT).await?;
    let keys: Vec<String> = read_dismissed(stored.as_ref())
        .into_iter()
        .filter(|kept| kept != key)
        .collect();
    write_pref_document(context, &DISMISSED_DOCUMENT, &json!({ "keys": keys })).await?;
    Ok(())
}

/// Un verdict : gardé, puis son effet chez Jellyfin (le cœur, ou « ne plus me proposer »).
pub async fn judge(
    context: &CoreContext,
    key: &str,
    item_id: Option<&str>,
    verdict: SwipeVerdict,
) -> Result<(), Refusal> {
    let kept = verdicts(context).await?;
    write_pref_document(context, &VERDICTS_DOCUMENT, &with_verdict(&kept, key, Some(verdict))).await?;
    match verdict {
        SwipeVerdict::Like | SwipeVerdict::Superlike => favorite(context, item_id, true).await,
        SwipeVerdict::Dislike => send_feedback(context, key, RecoFeedbackAction::NotInterested).await,
        SwipeVerdict::Skip => Ok(()),
    }
}

/// L'annulation : le verdict gardé part, et son effet est défait.
pub async fn undo(context: &CoreContext, key: &str, item_id: Option<&str>) -> Result<(), Refusal> {
    let kept = verdicts(context).await?;
    let previous = kept.iter().find(|(seen, _)| seen == key).map(|(_, verdict)| *verdict);
    write_pref_document(context, &VERDICTS_DOCUMENT, &with_verdict(&kept, key, None)).await?;
    match previous {
        Some(SwipeVerdict::Like | SwipeVerdict::Superlike) => favorite(context, item_id, false).await,
        Some(SwipeVerdict::Dislike) => forget_dismissed(context, key).await,
        _ => Ok(()),
    }
}

/// Le verso d'un titre de la bibliothèque ; sans titre de la bibliothèque, rien à dire.
pub async fn details(context: &CoreContext, item_id: Option<&str>) -> Result<Value, Refusal> {
    let Some(item_id) = item_id.filter(|id| !id.is_empty()) else {
        return Ok(json!({ "title": null, "overview": null, "runtimeMinutes": null, "seasons": null }));
    };
    let user = user_id(context)?;
    let item: MediaItem = context
        .jellyfin()?
        .get(&format!("/Users/{user}/Items/{item_id}"), &[("Fields", "Overview")])
        .await?;
    Ok(direct_details(&item))
}
