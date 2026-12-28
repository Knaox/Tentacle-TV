//! Ce que la zone DEMANDE au moteur — une fonction par modèle, typée. Aucune règle ici : la
//! demande part telle quelle, la réponse revient telle que le moteur l'a montée ; un refus est un
//! code (`Refused`), jamais un message.
use tentacle_client::wall::series_now::SeriesNow;
use tentacle_client::{
    CardImageSizes, CardModel, CardPage, CardsAnswerRemote, CardsIntentRemote, Client, HomePageModel, HomeRowKind,
    LibraryAnswer, LibraryBrowseAnswer, LibraryBrowseGesture, LibraryBrowseIntent, LibraryBrowseState, LibraryEntry,
    LibraryFacet, LibraryIntent, Refused, RemoteDataAnswer, RemoteDataIntent, RemoteHomeAnswer, RemoteHomeIntent,
    WallAnswer, WallIntent,
};

use crate::light::light_all;

/// Les tailles d'images des rangées (pixels réels) — celles du web (`PosterCard`, `EpisodeCard`).
pub const ROW_IMAGES: CardImageSizes = CardImageSizes {
    poster_height: 450,
    banner_height: 400,
    logo_height: tentacle_gpui_kit::title_logo::FILE_HEIGHT,
    quality: Some(90),
};

/// La page d'accueil entière (rangées décrites, bannière, état).
pub async fn home_page(client: Client) -> Result<HomePageModel, Refused> {
    match client
        .ask(LibraryIntent::RemoteHome(RemoteHomeIntent::HomePage {}))
        .await?
    {
        LibraryAnswer::RemoteHome(RemoteHomeAnswer::HomePage(page)) => Ok(*page),
        _ => Err(Refused::internal()),
    }
}

/// Les cartes d'une rangée de l'accueil, prêtes à dessiner (adresses d'images comprises).
pub async fn home_row_cards(
    client: Client,
    row: HomeRowKind,
    library: Option<(String, Option<String>)>,
) -> Result<Vec<CardModel>, Refused> {
    let (parent_id, collection_type) = match library {
        Some((id, kind)) => (Some(id), kind),
        None => (None, None),
    };
    let intent = CardsIntentRemote::HomeRowCards {
        row,
        parent_id,
        collection_type,
        data_saver: None,
        image_sizes: Some(ROW_IMAGES),
    };
    match client.ask(LibraryIntent::RemoteCards(intent)).await? {
        LibraryAnswer::RemoteCards(CardsAnswerRemote::HomeRowCards(cards)) => Ok(light_all(cards)),
        _ => Err(Refused::internal()),
    }
}

/// Les tailles d'images d'une page de catalogue (bibliothèque, liste) : les affiches de la
/// grille, et l'image de sa bannière en pleine largeur.
pub const PAGE_IMAGES: CardImageSizes = CardImageSizes {
    poster_height: 450,
    banner_height: 1080,
    logo_height: tentacle_gpui_kit::title_logo::FILE_HEIGHT,
    quality: Some(85),
};

/// Les bibliothèques du compte (nom, type, nombre de titres).
pub async fn libraries(client: Client) -> Result<Vec<LibraryEntry>, Refused> {
    match client
        .ask(LibraryIntent::RemoteData(RemoteDataIntent::Libraries {}))
        .await?
    {
        LibraryAnswer::RemoteData(RemoteDataAnswer::Libraries(entries)) => Ok(entries),
        _ => Err(Refused::internal()),
    }
}

/// Les nombres de l'en-tête d'une bibliothèque (`HEADER_COUNTS` du web) : tous, non vus, en
/// cours, favoris ; `None` : un compte n'a pas pu être lu.
pub async fn library_header_counts(client: Client, library_id: String) -> Result<Option<[u32; 4]>, Refused> {
    match client
        .ask(LibraryIntent::Wall(WallIntent::WallFacts { library_id }))
        .await?
    {
        LibraryAnswer::Wall(WallAnswer::WallFacts(facts)) => {
            Ok(facts.map(|facts| [facts.total, facts.unwatched, facts.resuming, facts.favorites]))
        }
        _ => Err(Refused::internal()),
    }
}

/// « Au hasard » : le prochain titre du tirage, sa carte entière, et ce qui reste à tirer.
pub async fn pick_one(
    client: &Client,
    library_id: String,
    state: LibraryBrowseState,
    deck: Vec<String>,
    shown: Option<String>,
) -> Result<(Option<CardModel>, Vec<String>), Refused> {
    let intent = WallIntent::WallPick {
        library_id,
        state: Box::new(state),
        deck,
        shown,
        image_sizes: Some(PAGE_IMAGES),
    };
    match client.ask(LibraryIntent::Wall(intent)).await? {
        LibraryAnswer::Wall(WallAnswer::WallPick(pick)) => Ok((pick.card.map(|card| *card), pick.deck)),
        _ => Err(Refused::internal()),
    }
}

/// L'ordre où cette bibliothèque, rangée par couleur, s'est montrée la dernière fois ; vide : jamais, ou une barre filtrée.
pub async fn kept_order(client: &Client, library_id: String, state: LibraryBrowseState) -> Vec<String> {
    let state = Box::new(state);
    let intent = WallIntent::WallKeptOrder { library_id, state };
    match client.ask(LibraryIntent::Wall(intent)).await {
        Ok(LibraryAnswer::Wall(WallAnswer::WallKeptOrder(ids))) => ids,
        _ => Vec::new(),
    }
}

/// Garde cet ordre pour l'ouverture suivante. Un souvenir : un refus ne se dit pas.
pub async fn keep_order(client: Client, library_id: String, state: LibraryBrowseState, ids: Vec<String>) {
    let state = Box::new(state);
    let intent = WallIntent::WallKeepOrder { library_id, state, ids };
    let _ = client.ask(LibraryIntent::Wall(intent)).await;
}

/// Les affiches de ces titres, comme une page de la grille.
pub async fn grid_cards(client: Client, ids: Vec<String>) -> Result<Vec<CardModel>, Refused> {
    let intent = CardsIntentRemote::CardsByIds {
        ids,
        image_sizes: Some(PAGE_IMAGES),
    };
    match client.ask(LibraryIntent::RemoteCards(intent)).await? {
        LibraryAnswer::RemoteCards(CardsAnswerRemote::CardsByIds(cards)) => Ok(light_all(cards)),
        _ => Err(Refused::internal()),
    }
}

/// La série en cours d'une bibliothèque de séries.
pub async fn series_now(client: Client, library_id: String) -> Result<Option<SeriesNow>, Refused> {
    let intent = WallIntent::WallSeriesNow {
        library_id,
        image_sizes: Some(PAGE_IMAGES),
    };
    match client.ask(LibraryIntent::Wall(intent)).await? {
        LibraryAnswer::Wall(WallAnswer::WallSeriesNow(now)) => Ok(now),
        _ => Err(Refused::internal()),
    }
}

/// L'état de la grille lu dans l'adresse (`?q=…&genres=…`) — la règle est au moteur.
pub async fn browse_parse(client: &Client, query: String) -> Result<LibraryBrowseState, Refused> {
    match client
        .ask(LibraryIntent::Browse(LibraryBrowseIntent::Parse { query }))
        .await?
    {
        LibraryAnswer::Browse(LibraryBrowseAnswer::Parse(state)) => Ok(*state),
        _ => Err(Refused::internal()),
    }
}

/// Un filtre est-il posé (`hasActiveFilters`, la recherche n'en est pas) ? La règle est au moteur.
pub async fn browse_narrowed(client: &Client, state: LibraryBrowseState) -> Result<bool, Refused> {
    let intent = LibraryBrowseIntent::View {
        state: Box::new(state),
        audio_languages: None,
        subtitle_languages: None,
    };
    match client.ask(LibraryIntent::Browse(intent)).await? {
        LibraryAnswer::Browse(LibraryBrowseAnswer::View(view)) => Ok(view.has_active_filters),
        _ => Err(Refused::internal()),
    }
}

/// Un geste sur la barre d'une bibliothèque : l'état suivant (la règle est au moteur).
pub async fn browse_apply(
    client: &Client,
    state: LibraryBrowseState,
    gesture: LibraryBrowseGesture,
) -> Result<LibraryBrowseState, Refused> {
    let intent = LibraryBrowseIntent::Apply {
        state: Box::new(state),
        gesture,
        base: String::new(),
    };
    match client.ask(LibraryIntent::Browse(intent)).await? {
        LibraryAnswer::Browse(LibraryBrowseAnswer::Apply(applied)) => Ok(applied.state),
        _ => Err(Refused::internal()),
    }
}

/// Une page de la grille d'une bibliothèque, en cartes, d'après l'état de sa barre.
pub async fn library_page_cards(
    client: Client,
    library_id: String,
    state: LibraryBrowseState,
    start: i64,
) -> Result<CardPage, Refused> {
    let intent = CardsIntentRemote::BrowseCards {
        library_id,
        state: Box::new(state),
        page_start: Some(start),
        image_sizes: Some(PAGE_IMAGES),
    };
    match client.ask(LibraryIntent::RemoteCards(intent)).await? {
        LibraryAnswer::RemoteCards(CardsAnswerRemote::BrowseCards(page)) => Ok(CardPage {
            cards: light_all(page.cards),
            ..*page
        }),
        _ => Err(Refused::internal()),
    }
}

/// Les genres d'une bibliothèque (le menu « Genres »).
pub async fn library_genres(client: Client, library_id: String) -> Result<Vec<LibraryFacet>, Refused> {
    let intent = RemoteDataIntent::LibraryGenres { library_id };
    match client.ask(LibraryIntent::RemoteData(intent)).await? {
        LibraryAnswer::RemoteData(RemoteDataAnswer::LibraryGenres(genres)) => Ok(genres),
        _ => Err(Refused::internal()),
    }
}

/// Les cartes de titres déjà lus (`cardModels`) : leurs images, leurs marqueurs, leur durée.
pub async fn card_models(client: &Client, items: Vec<tentacle_client::MediaItem>) -> Result<Vec<CardModel>, Refused> {
    if items.is_empty() {
        return Ok(Vec::new());
    }
    let intent = CardsIntentRemote::CardModels {
        items,
        rating_scope: None,
        poster_mode: None,
        image_sizes: Some(ROW_IMAGES),
    };
    match client.ask(LibraryIntent::RemoteCards(intent)).await? {
        LibraryAnswer::RemoteCards(CardsAnswerRemote::CardModels(models)) => Ok(models),
        _ => Err(Refused::internal()),
    }
}

/// La carte d'un titre de la bibliothèque, d'après son identifiant (`item`, puis `cardModels`).
pub async fn card_of(client: Client, item_id: String) -> Result<CardModel, Refused> {
    let intent = LibraryIntent::RemoteData(RemoteDataIntent::Item { item_id });
    let LibraryAnswer::RemoteData(RemoteDataAnswer::Item(item)) = client.ask(intent).await? else {
        return Err(Refused::internal());
    };
    card_models(&client, vec![*item])
        .await?
        .into_iter()
        .next()
        .ok_or_else(Refused::internal)
}
