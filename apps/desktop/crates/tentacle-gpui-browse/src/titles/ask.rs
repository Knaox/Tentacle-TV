//! Ce que les titres hors bibliothèque DEMANDENT au moteur — une fonction par intention, typée.
//! Un refus de la porte vaut « la fonction n'existe pas » : jamais une erreur à l'écran.
use std::collections::BTreeMap;

use tentacle_client::{
    AbsentAnswer, AbsentFace, AbsentIntent, AbsentMarks, CardsAnswer, CardsIntent, Client, ExtensionsAnswer,
    ExtensionsIntent, ExternalCardAsk, ExternalCardOverlay, ExternalCardOverlayInput, ExternalCardVariant,
    ExternalFilmographyAsk, ExternalSearchAsk, ExternalSearchPass, LibraryAnswer, LibraryIntent, MarkKind, MyTitle,
    RemoteAnswer, RemoteIntent, SeasonSheet, TitleRequestOutcome, TitleSeason, TitleState, TitlesGate, ViewsAnswer,
    ViewsIntent,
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

/// Le survol d'une carte absente de chaque variante (`externalCardOverlay`), pour un titre IDENTIFIÉ
/// (clé TMDB) : l'offre de l'extension, propre à chaque titre, se pose au dessin.
pub async fn overlays(client: &Client, variants: &[ExternalCardVariant]) -> Option<Vec<ExternalCardOverlay>> {
    let cards = variants
        .iter()
        .map(|variant| ExternalCardAsk {
            card: ExternalCardOverlayInput {
                variant: *variant,
                request: None,
                identified: true,
                likes: None,
                surface: None,
            },
            state: None,
            title: None,
        })
        .collect();
    match client
        .ask(LibraryIntent::Cards(CardsIntent::ExternalCardOverlay { cards }))
        .await
    {
        Ok(LibraryAnswer::Cards(CardsAnswer::ExternalCardOverlay(views))) => {
            Some(views.into_iter().map(|view| view.overlay).collect())
        }
        _ => None,
    }
}

async fn views(client: &Client, intent: ViewsIntent) -> Option<ViewsAnswer> {
    match client.ask(ExtensionsIntent::Views(intent)).await {
        Ok(ExtensionsAnswer::Views(answer)) => Some(answer),
        _ => None,
    }
}

/// Ce que le compte a posé sur des titres absents ; `None` : le serveur ne l'a pas dit.
pub async fn marks(client: &Client) -> Option<AbsentMarks> {
    match client.ask(LibraryIntent::Absent(AbsentIntent::AbsentMarks {})).await {
        Ok(LibraryAnswer::Absent(AbsentAnswer::AbsentMarks(marks))) => Some(marks),
        _ => None,
    }
}

/// Pose ou retire Ma liste ou J'aime d'un titre absent ; rend l'état tenu, `None` : le geste n'est pas passé.
pub async fn mark(client: &Client, face: AbsentFace, kind: MarkKind, on: bool) -> Option<bool> {
    let intent = AbsentIntent::AbsentMark {
        face: Box::new(face),
        kind,
        on: Some(on),
    };
    match client.ask(LibraryIntent::Absent(intent)).await {
        Ok(LibraryAnswer::Absent(AbsentAnswer::AbsentMark(outcome))) => Some(outcome.on),
        _ => None,
    }
}

/// Ce que le compte peut faire des titres hors bibliothèque.
pub async fn gate(client: &Client) -> Option<TitlesGate> {
    match ask(client, RemoteIntent::TitlesGate {}).await {
        Some(RemoteAnswer::TitlesGate(gate)) => Some(gate),
        _ => None,
    }
}

/// Les titres que le compte attend, par clé.
pub async fn mine(client: &Client, lang: &str) -> BTreeMap<String, MyTitle> {
    let lang = lang.to_owned();
    match ask(client, RemoteIntent::MyTitles { lang }).await {
        Some(RemoteAnswer::MyTitles(titles)) => titles.into_iter().map(|title| (title.key.clone(), title)).collect(),
        _ => BTreeMap::new(),
    }
}

/// La note du compte sur un titre absent (1 à 10) ; `None` : pas de note, ou illisible.
pub async fn score(client: &Client, key: String) -> Option<f64> {
    match views(client, ViewsIntent::ViewScore { title: key }).await? {
        ViewsAnswer::ViewScore(score) => score.score,
        _ => None,
    }
}

/// Pose la note du compte (1 à 10) sur un titre absent, ou la retire (`None`) ; rend la note tenue.
pub async fn rate(client: &Client, key: String, score: Option<f64>) -> Option<Option<f64>> {
    match views(client, ViewsIntent::ViewRate { title: key, score }).await? {
        ViewsAnswer::ViewRate(score) => Some(score.score),
        _ => None,
    }
}
