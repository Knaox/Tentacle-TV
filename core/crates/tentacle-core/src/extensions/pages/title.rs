//! Les gestes de l'APP sur un titre TMDB qu'une vue montre (`title`) : le
//! moteur dit où est ce titre dans la bibliothèque du compte (`/api/tmdb/resolve`,
//! au nom du compte : ses droits Jellyfin s'appliquent) — l'écran ouvre alors
//! la fiche, la lecture ou la bande-annonce de l'app. Noter, Ma liste et
//! « j'aime » s'écrivent par `marks` (tout de suite pour un titre présent, « à
//! son arrivée » pour un titre absent) — pour le client qui DÉCLARE savoir les
//! faire ; aux autres, `prune` retire ces gestes : jamais un bouton qui ne fait rien.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::extensions::titles::parse_title_key;
use crate::extensions::views::ViewTitleAct;

/// Ce que CE client sait faire d'un titre TMDB d'une vue : ouvrir, lire, la bande-annonce —
/// toujours ; noter, Ma liste, « j'aime » — s'il déclare savoir poser les marques du compte.
pub fn title_act_served(act: ViewTitleAct, marks: bool) -> bool {
    match act {
        ViewTitleAct::Open | ViewTitleAct::Play | ViewTitleAct::Trailer => true,
        ViewTitleAct::Rate | ViewTitleAct::Watchlist | ViewTitleAct::Like => marks,
    }
}

/// Où est un titre TMDB pour ce compte.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ExtViewTitleTarget")]
pub struct TitleTarget {
    /// « movie » ou « tv ».
    pub media_type: String,
    pub tmdb_id: i64,
    /// Le titre dans la bibliothèque du compte, s'il y est (et s'il lui est permis).
    pub item_id: Option<String>,
}

/// Résout un titre TMDB (« movie:603 ») pour ce compte.
pub async fn resolve_title(context: &CoreContext, key: &str) -> Result<TitleTarget, Refusal> {
    let parsed = parse_title_key(key).ok_or(Refusal("title_invalid"))?;
    let media_type = parsed.media_type.as_str().to_owned();
    let tmdb_id = parsed.tmdb_id.to_string();
    let reply: Value = context
        .tentacle()?
        .get_with(
            "/api/tmdb/resolve",
            &[("tmdbId", tmdb_id.as_str()), ("mediaType", media_type.as_str())],
        )
        .await?;
    let item_id = reply
        .get("jellyfinId")
        .and_then(Value::as_str)
        .filter(|id| {
            !id.is_empty() && id.len() <= 64 && id.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        })
        .map(str::to_owned);
    Ok(TitleTarget {
        media_type,
        tmdb_id: parsed.tmdb_id,
        item_id,
    })
}
