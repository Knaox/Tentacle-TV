//! Ce que les titres hors bibliothèque DEMANDENT au moteur — une fonction par intention, typée.
//! Un refus de la porte vaut « la fonction n'existe pas » : jamais une erreur à l'écran.
use std::collections::BTreeMap;

use tentacle_client::{
    Client, ExtensionsAnswer, ExtensionsIntent, ExternalFilmographyAsk, ExternalSearchAsk, ExternalSearchPass,
    RemoteAnswer, RemoteIntent, SeasonSheet, TitleRequestOutcome, TitleSeason, TitleState,
};

async fn ask(client: &Client, intent: RemoteIntent) -> Option<RemoteAnswer> {
    match client.ask(ExtensionsIntent::Remote(intent)).await {
        Ok(ExtensionsAnswer::Remote(answer)) => Some(answer),
        _ => None,
    }
}

/// Une passe de la recherche hors bibliothèque ; rien : aucune section, et l'on ne repasse pas.
pub async fn search_pass(client: &Client, search: ExternalSearchAsk) -> ExternalSearchPass {
    match ask(client, RemoteIntent::ExternalSearch(search)).await {
        Some(RemoteAnswer::ExternalSearch(pass)) => *pass,
        _ => ExternalSearchPass::default(),
    }
}

/// Où en sont ces titres (« movie:603 ») : la pastille au repos, l'offre au survol.
pub async fn states(client: &Client, keys: Vec<String>, lang: &str) -> BTreeMap<String, TitleState> {
    if keys.is_empty() {
        return BTreeMap::new();
    }
    let intent = RemoteIntent::TitleStates {
        keys,
        lang: lang.to_owned(),
    };
    match ask(client, intent).await {
        Some(RemoteAnswer::TitleStates(states)) => states,
        _ => BTreeMap::new(),
    }
}

/// Le geste « demander » ; `None` : la demande n'a pas pu partir.
pub async fn request(
    client: &Client,
    key: String,
    lang: &str,
    seasons: Option<Vec<i64>>,
) -> Option<TitleRequestOutcome> {
    let intent = RemoteIntent::TitleRequest {
        key,
        lang: lang.to_owned(),
        seasons,
    };
    match ask(client, intent).await {
        Some(RemoteAnswer::TitleRequest(outcome)) => outcome,
        _ => None,
    }
}

/// La feuille des saisons d'une série : ce que l'extension dit, et ce que la bibliothèque a.
pub async fn season_sheet(client: &Client, key: String, lang: &str, series_id: Option<String>) -> SeasonSheet {
    let intent = RemoteIntent::TitleSeasonSheet {
        key,
        lang: lang.to_owned(),
        series_id,
    };
    match ask(client, intent).await {
        Some(RemoteAnswer::TitleSeasonSheet(sheet)) => *sheet,
        _ => SeasonSheet {
            answer: None,
            library: Vec::new(),
        },
    }
}

/// Les saisons manquantes qui se demandent encore, par série (« tv:1396 ») ; une série complète n'y est pas.
pub async fn gaps(client: &Client, keys: Vec<String>, lang: &str) -> BTreeMap<String, Vec<TitleSeason>> {
    if keys.is_empty() {
        return BTreeMap::new();
    }
    let intent = RemoteIntent::TitleGaps {
        keys,
        lang: lang.to_owned(),
    };
    match ask(client, intent).await {
        Some(RemoteAnswer::TitleGaps(gaps)) => gaps,
        _ => BTreeMap::new(),
    }
}

/// La filmographie hors bibliothèque d'une personne ; rien : aucune section.
pub async fn filmography(client: &Client, person: ExternalFilmographyAsk) -> ExternalSearchPass {
    match ask(client, RemoteIntent::ExternalFilmography(person)).await {
        Some(RemoteAnswer::ExternalFilmography(pass)) => *pass,
        _ => ExternalSearchPass::default(),
    }
}
