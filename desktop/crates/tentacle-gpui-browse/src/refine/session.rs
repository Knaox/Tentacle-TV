//! La SÉANCE d'« Affiner » côté moteur (`discovery.refine*`) : l'état réduit par le moteur
//! (`refineReduce`), les lots (`refineDeck`), les verdicts et annulations (`refineJudge`,
//! `refineUndo`), le verso d'une carte (`refineDetails`). La page ne fait que les demander
//! (les demandes de l'écran Dioxus, `tentacle-screens-fiche/src/swipe/session.rs`).
use serde_json::Value;
use tentacle_client::{
    Client, DiscoveryAnswer, DiscoveryIntent, RefineAnswer, RefineIntent, SwipeAction, SwipeCounts, SwipeDeck,
    SwipeMediaType, SwipeVerdict,
};
use tentacle_gpui_kit::i18n;

async fn refine(client: &Client, intent: RefineIntent) -> Option<RefineAnswer> {
    match client.ask(DiscoveryIntent::Refine(intent)).await.ok()? {
        DiscoveryAnswer::Refine(answer) => Some(answer),
        _ => None,
    }
}

/// L'état après une action, et les clés à exclure du lot suivant.
pub async fn reduce(client: &Client, state: SwipeDeck, action: SwipeAction) -> Option<(SwipeDeck, Vec<String>)> {
    let intent = RefineIntent::RefineReduce {
        state: Some(state),
        actions: vec![action],
    };
    match refine(client, intent).await? {
        RefineAnswer::RefineReduce(mut steps) => steps.pop().map(|step| (step.state, step.exclude)),
        _ => None,
    }
}

/// La langue de la pile (`swipeLangOf`).
fn swipe_lang() -> String {
    i18n::current_lang().code().to_owned()
}

/// Un lot : ses cartes, ses compteurs, et si la clé TMDB est posée (`None` : refusé).
pub async fn next_batch(client: &Client, exclude: Vec<String>) -> Option<(Vec<Value>, Option<SwipeCounts>, bool)> {
    let ask = RefineIntent::RefineDeck {
        lang: swipe_lang(),
        exclude,
    };
    let RefineAnswer::RefineDeck(page) = refine(client, ask).await? else {
        return None;
    };
    let cards = page.get("cards").and_then(Value::as_array).cloned().unwrap_or_default();
    let counts = page
        .get("counts")
        .cloned()
        .and_then(|value| serde_json::from_value(value).ok());
    let tmdb = page.get("tmdbConfigured").and_then(Value::as_bool).unwrap_or(true);
    Some((cards, counts, tmdb))
}

fn media_of(card: &Value) -> Option<(SwipeMediaType, f64)> {
    let kind = match card.get("mediaType").and_then(Value::as_str)? {
        "movie" => SwipeMediaType::Movie,
        _ => SwipeMediaType::Tv,
    };
    Some((kind, card.get("tmdbId").and_then(Value::as_f64)?))
}

/// Le verdict (ou son annulation, `None`) écrit chez le serveur ; `false` : refusé.
pub async fn write(client: &Client, card: &Value, verdict: Option<SwipeVerdict>) -> bool {
    let Some((media_type, tmdb_id)) = media_of(card) else {
        return false;
    };
    // Le titre de la bibliothèque : son cœur, quand la pile est celle du moteur (direct).
    let item_id = card.get("jellyfinItemId").and_then(Value::as_str).map(str::to_owned);
    let intent = match verdict {
        Some(verdict) => RefineIntent::RefineJudge {
            media_type,
            tmdb_id,
            verdict,
            item_id,
        },
        None => RefineIntent::RefineUndo {
            media_type,
            tmdb_id,
            item_id,
        },
    };
    refine(client, intent).await.is_some()
}

/// Le verso d'une carte (titre dans la langue, synopsis, durée ou saisons).
pub async fn details(client: &Client, card: &Value) -> Option<Value> {
    let (media_type, tmdb_id) = media_of(card)?;
    let item_id = card.get("jellyfinItemId").and_then(Value::as_str).map(str::to_owned);
    let intent = RefineIntent::RefineDetails {
        media_type,
        tmdb_id,
        lang: swipe_lang(),
        item_id,
    };
    match refine(client, intent).await? {
        RefineAnswer::RefineDetails(details) => Some(details),
        _ => None,
    }
}

/// La clé d'une carte.
pub fn key_of(card: &Value) -> String {
    card.get("key").and_then(Value::as_str).unwrap_or_default().to_owned()
}
