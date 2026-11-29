//! La page PUBLIQUE d'un partage (`/share/:token`) — ce que le serveur dit du
//! lien, prêt à afficher : une liste (Ma liste, titres aimés) avec son bilan et
//! l'affiche de chaque titre (portage de `shareSummary.ts`), ou des statistiques
//! (relayées telles quelles). Un visiteur n'a pas forcément de session : le
//! serveur se joint alors à l'adresse de la page (le web), sans jeton.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::session::{TentacleAccess, TentacleClient};
use crate::text::encode_uri_component;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "SharedListItemView")]
pub struct SharedItem {
    /// Vide : un titre aimé absent du serveur (ni fiche, ni ajout).
    pub id: String,
    pub name: String,
    pub kind: String,
    pub year: Option<f64>,
    pub poster_url: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", tag = "kind")]
#[ts(export, rename = "SharedView")]
pub enum SharedView {
    /// Une liste : `listKind` vaut `watchlist` ou `likes`.
    #[serde(rename_all = "camelCase")]
    List {
        owner_username: String,
        list_kind: String,
        items: Vec<SharedItem>,
        total: f64,
        movies: f64,
        series: f64,
        off_server: f64,
    },
    /// Des statistiques : la réponse du serveur, telle quelle.
    Stats {
        #[ts(type = "unknown")]
        stats: Value,
    },
}

/// Le serveur à joindre : celui de la session, sinon celui de la page (web), sans jeton.
pub(super) fn server(context: &CoreContext) -> Result<TentacleClient, Refusal> {
    if let Ok(client) = context.tentacle() {
        return Ok(client);
    }
    let server_url = context.session.settings().web_server_url.ok_or(Refusal("no_server"))?;
    Ok(TentacleClient::new(
        context,
        TentacleAccess {
            server_url,
            token: None,
            with_credentials: true,
        },
    ))
}

/// L'affiche d'un titre partagé : le proxy public de Jellyfin pour la bibliothèque, l'affiche TMDB sinon.
pub fn poster_url(item: &Value) -> Option<String> {
    let id = item["Id"].as_str().filter(|id| !id.is_empty());
    let Some(id) = id else {
        return item["PosterUrl"].as_str().map(str::to_owned);
    };
    let tag = item["ImageTags"]["Primary"]
        .as_str()
        .map(|tag| format!("&tag={tag}"))
        .unwrap_or_default();
    Some(format!(
        "/api/jellyfin/Items/{id}/Images/Primary?fillHeight=450&quality=90{tag}"
    ))
}

pub fn view_of(body: Value) -> SharedView {
    if body["kind"] == "stats" {
        return SharedView::Stats { stats: body };
    }
    let items: Vec<Value> = body["items"].as_array().cloned().unwrap_or_default();
    let mut view = SharedView::List {
        owner_username: body["ownerUsername"].as_str().unwrap_or("").to_owned(),
        list_kind: body["kind"].as_str().unwrap_or("watchlist").to_owned(),
        total: items.len() as f64,
        movies: items.iter().filter(|item| item["Type"] == "Movie").count() as f64,
        series: items.iter().filter(|item| item["Type"] == "Series").count() as f64,
        off_server: items
            .iter()
            .filter(|item| item["Id"].as_str().is_none_or(str::is_empty))
            .count() as f64,
        items: Vec::new(),
    };
    if let SharedView::List { items: rows, .. } = &mut view {
        *rows = items
            .iter()
            .map(|item| SharedItem {
                id: item["Id"].as_str().unwrap_or("").to_owned(),
                name: item["Name"].as_str().unwrap_or("").to_owned(),
                kind: item["Type"].as_str().unwrap_or("").to_owned(),
                year: item["ProductionYear"].as_f64(),
                poster_url: poster_url(item),
            })
            .collect();
    }
    view
}

/// La vue publique d'un lien, dans la langue du visiteur.
pub async fn shared_view(context: &CoreContext, token: &str, lang: &str) -> Result<SharedView, Refusal> {
    let path = format!("/api/share/{}", encode_uri_component(token));
    let body: Value = server(context)?.get_with(&path, &[("lang", lang)]).await?;
    Ok(view_of(body))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_list_is_summed_up_and_its_posters_come_from_the_public_proxy() {
        let body = json!({ "ownerUsername": "Alice", "kind": "likes", "items": [
            { "Id": "a", "Name": "Dune", "Type": "Movie", "ProductionYear": 2021, "ImageTags": { "Primary": "t1" } },
            { "Id": "", "Name": "Hors serveur", "Type": "Series", "PosterUrl": "https://image.tmdb.org/p.jpg" } ] });
        let SharedView::List {
            items,
            total,
            movies,
            series,
            off_server,
            list_kind,
            ..
        } = view_of(body)
        else {
            panic!("une liste");
        };
        assert_eq!((total, movies, series, off_server), (2.0, 1.0, 1.0, 1.0));
        assert_eq!(list_kind, "likes");
        assert_eq!(
            items[0].poster_url.as_deref(),
            Some("/api/jellyfin/Items/a/Images/Primary?fillHeight=450&quality=90&tag=t1")
        );
        assert_eq!(items[1].poster_url.as_deref(), Some("https://image.tmdb.org/p.jpg"));
        assert!(matches!(
            view_of(json!({ "kind": "stats", "totals": {} })),
            SharedView::Stats { .. }
        ));
    }
}
