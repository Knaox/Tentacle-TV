//! LES TITRES HORS BIBLIOTHÈQUE, demandés par une app sans couche HTTP à elle
//! (le bureau) : le moteur trouve la source (`title_provider`, la première
//! extension active et configurée qui déclare `titles`), bâtit l'adresse de sa
//! route (règles pures d'à côté), envoie au nom du compte, valide la réponse.
//!
//! Une route que l'extension ne déclare pas, une réponse illisible, un refus :
//! la fonction n'existe pas pour ce compte — jamais une erreur à l'écran.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::active::active_plugins;
use crate::context::CoreContext;
use crate::extensions::search::short_plugin_name;
use crate::extensions::text::{bounded_text, field};
use crate::extensions::title_request::title_request_body;
use crate::extensions::title_seasons::{
    TitleSeason, TitleSeasonsAnswer, read_title_gaps, read_title_seasons, requestable_gaps,
};
use crate::extensions::title_state::{TitleRequestOutcome, TitleState, read_title_request_outcome, read_title_states};
use crate::extensions::titles::{
    TITLE_STATE_BATCH, TitleProvider, my_titles_url, parse_title_key, title_gaps_url, title_provider,
    title_request_url, title_seasons_url, title_state_url, titles_access_url,
};
use crate::extensions::titles_mine::{MyTitle, read_my_titles, read_titles_access};
use crate::host::HttpMethod;
use crate::library::remote::fetch::Remote;

/// Ce que le compte peut faire des titres hors bibliothèque — la porte de toutes les entrées de l'app.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ExtTitlesGate")]
pub struct TitlesGate {
    /// Une extension dit où en sont les titres que la bibliothèque n'a pas.
    pub available: bool,
    /// Le compte peut demander : la route est déclarée ET l'extension ne le lui refuse pas.
    pub can_request: bool,
    /// Les saisons d'une série se choisissent sur place.
    pub seasons: bool,
    /// Les saisons manquantes des séries de la bibliothèque se lisent.
    pub gaps: bool,
    /// Les titres que le compte attend se lisent.
    pub mine: bool,
    /// Le nom court de l'extension, tel que SON manifeste le donne.
    pub source: Option<String>,
}

/// La source des titres de cette session et le nom de son extension.
async fn provider(context: &CoreContext) -> Option<(TitleProvider, Option<String>)> {
    let plugins = active_plugins(context).await;
    let provider = title_provider(&plugins)?;
    let name = plugins
        .iter()
        .find(|plugin| field(plugin, "pluginId").and_then(Value::as_str) == Some(provider.plugin_id.as_str()))
        .and_then(|plugin| bounded_text(field(plugin, "name"), 80))
        .map(|name| short_plugin_name(&name));
    Some((provider, name))
}

/// `GET` une route d'extension ; tout refus et toute réponse illisible : rien.
async fn read(context: &CoreContext, url: &str) -> Option<Value> {
    let client = context.tentacle().ok()?;
    let path = url.split('?').next().unwrap_or_default();
    let response = client
        .send(client.request(HttpMethod::Get, url, &[]), path)
        .await
        .ok()?;
    response.json::<Value>()
}

pub async fn titles_gate(context: &CoreContext) -> TitlesGate {
    let Some((provider, source)) = provider(context).await else {
        return TitlesGate::default();
    };
    // Le droit du compte : une extension qui ne le déclare pas ne refuse personne ; une réponse
    // illisible vaut un refus (fermé à l'échec).
    let allowed = match titles_access_url(&provider) {
        None => true,
        Some(url) => read(context, &url)
            .await
            .and_then(|raw| read_titles_access(Some(&raw)))
            .is_some_and(|access| access.request),
    };
    TitlesGate {
        available: true,
        can_request: allowed && provider.request_path.is_some(),
        seasons: allowed && provider.seasons_path.is_some(),
        gaps: allowed && provider.gaps_path.is_some(),
        mine: provider.mine_path.is_some(),
        source,
    }
}

/// Où en sont ces titres : une question par paquet de `TITLE_STATE_BATCH` clés ; une clé illisible est sautée.
pub async fn title_states(context: &CoreContext, keys: &[String], lang: &str) -> BTreeMap<String, TitleState> {
    let mut out = BTreeMap::new();
    let keys: Vec<String> = keys
        .iter()
        .filter(|key| parse_title_key(key).is_some())
        .cloned()
        .collect();
    let Some((provider, _)) = provider(context).await else {
        return out;
    };
    for batch in keys.chunks(TITLE_STATE_BATCH) {
        if let Some(raw) = read(context, &title_state_url(&provider, batch, lang)).await {
            out.extend(read_title_states(Some(&raw), batch));
        }
    }
    out
}

/// Le geste « demander » : sa réponse lue, ou rien (route absente, clé illisible, refus du réseau).
pub async fn request_title(
    context: &CoreContext,
    key: &str,
    lang: &str,
    seasons: Option<Vec<i64>>,
) -> Option<TitleRequestOutcome> {
    let parsed = parse_title_key(key)?;
    let (provider, _) = provider(context).await?;
    let url = title_request_url(&provider)?;
    let client = context.tentacle().ok()?;
    let body = title_request_body(parsed, lang, seasons, None);
    let request = client.request(HttpMethod::Post, &url, &[]).json(&body);
    let response = client.send(request, &url).await.ok()?;
    read_title_request_outcome(response.json::<Value>().as_ref())
}

/// Les saisons d'une série, à choisir sur place ; `None` : l'extension ne le sait pas faire.
pub async fn title_seasons(context: &CoreContext, key: &str, lang: &str) -> Option<TitleSeasonsAnswer> {
    let (provider, _) = provider(context).await?;
    let url = title_seasons_url(&provider, key, lang)?;
    Some(read_title_seasons(read(context, &url).await.as_ref()))
}

/// Les saisons MANQUANTES qui se demandent encore, par série ; une série complète n'y est pas.
pub async fn title_gaps(context: &CoreContext, keys: &[String], lang: &str) -> BTreeMap<String, Vec<TitleSeason>> {
    let mut out = BTreeMap::new();
    let Some((provider, _)) = provider(context).await else {
        return out;
    };
    for batch in keys.chunks(TITLE_STATE_BATCH) {
        let Some(url) = title_gaps_url(&provider, batch, lang) else {
            continue;
        };
        let Some(raw) = read(context, &url).await else {
            continue;
        };
        for (key, seasons) in read_title_gaps(Some(&raw), batch) {
            let open = requestable_gaps(&seasons);
            if !open.is_empty() {
                out.insert(key, open);
            }
        }
    }
    out
}

/// Les titres que le compte attend, les plus récents d'abord (l'ordre de l'extension).
pub async fn my_titles(context: &CoreContext, lang: &str) -> Vec<MyTitle> {
    let Some((provider, _)) = provider(context).await else {
        return Vec::new();
    };
    let Some(url) = my_titles_url(&provider, lang, None) else {
        return Vec::new();
    };
    read_my_titles(read(context, &url).await.as_ref())
}

/// Ce que la feuille des saisons d'une série lit en une fois.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ExtSeasonSheet")]
pub struct SeasonSheet {
    /// Les saisons selon l'extension ; `null` : elle ne sait pas les dire.
    pub answer: Option<TitleSeasonsAnswer>,
    /// Les numéros des saisons que la bibliothèque A (vide : le titre n'y est pas, ou rien de lu).
    pub library: Vec<i64>,
}

/// Les saisons que la bibliothèque A d'une série (`librarySeasonNumbers`) : leurs numéros, lus
/// sur ses saisons Jellyfin — une saison « virtuelle » (épisodes manquants montrés sans fichier)
/// n'est pas là. Illisible : aucune, la feuille se fie alors à l'extension.
async fn library_seasons(context: &CoreContext, series_id: &str) -> Vec<i64> {
    let plain = !series_id.is_empty()
        && series_id.len() <= 64
        && series_id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-');
    let Some(remote) = plain.then(|| Remote::open(context).ok()).flatten() else {
        return Vec::new();
    };
    let path = format!("/Shows/{series_id}/Seasons");
    let Ok(body) = remote.get::<Value>(&path, &[("userId", &remote.user_id)]).await else {
        return Vec::new();
    };
    let items = field(&body, "Items").and_then(Value::as_array);
    items
        .into_iter()
        .flatten()
        .filter(|season| field(season, "LocationType").and_then(Value::as_str) != Some("Virtual"))
        .filter_map(|season| field(season, "IndexNumber").and_then(Value::as_i64))
        .collect()
}

/// La feuille des saisons : ce que l'extension dit, et ce que la bibliothèque a (`series_id` : la
/// série dans la bibliothèque, quand elle y est).
pub async fn season_sheet(context: &CoreContext, key: &str, lang: &str, series_id: Option<&str>) -> SeasonSheet {
    let library = match series_id {
        Some(id) => library_seasons(context, id).await,
        None => Vec::new(),
    };
    SeasonSheet {
        answer: title_seasons(context, key, lang).await,
        library,
    }
}
