//! LES SOURCES de « Combien de temps avez-vous ? », lues d'un coup : les reprises, les épisodes suivants, Ma
//! liste, les titres que la page recommande ; puis, s'il n'y a pas là de quoi choisir, la bibliothèque.
use super::pick::{Pick, Source};
use super::{ENOUGH, TimeBudgetCards, picks, picks_of};
use crate::context::CoreContext;
use crate::discovery::reco_gate::join2;
use crate::door::Refusal;
use crate::library::cards::image_url::CardImageSizes;
use crate::library::catalog::browse::BrowseState;
use crate::library::remote::account::UserList;
use crate::library::remote::card_model::CardModel;
use crate::library::remote::cards_door::{self, CardsAnswerRemote, CardsIntentRemote, HomeRowKind};
use crate::library::remote::fetch::Remote;
use crate::library::remote::libraries::library_views;

/// Les titres recommandés lus au plus : au-delà, ils ne tiendraient pas à l'écran.
const SUGGESTED_MOST: usize = 60;
/// Les bibliothèques de films où l'on cherche.
const LIBRARIES_MOST: usize = 2;

/// Ce que la porte demande.
pub struct Ask {
    pub suggested: Vec<String>,
    pub long: bool,
    pub image_sizes: Option<CardImageSizes>,
}

/// Une source en panne n'éteint pas les autres.
async fn cards(context: &CoreContext, intent: CardsIntentRemote) -> Vec<CardModel> {
    match cards_door::handle(context, intent).await {
        Ok(
            CardsAnswerRemote::HomeRowCards(cards)
            | CardsAnswerRemote::UserListCards(cards)
            | CardsAnswerRemote::CardsByIds(cards),
        ) => cards,
        Ok(CardsAnswerRemote::BrowseCards(page)) => page.cards,
        _ => Vec::new(),
    }
}

fn row(row: HomeRowKind, image_sizes: Option<CardImageSizes>) -> CardsIntentRemote {
    CardsIntentRemote::HomeRowCards {
        row,
        parent_id: None,
        collection_type: None,
        data_saver: None,
        image_sizes,
    }
}

/// Les films pas encore vus, `by` d'abord (Jellyfin trie) : une page par bibliothèque de films.
async fn unseen(context: &CoreContext, by: &str, image_sizes: Option<CardImageSizes>) -> Vec<CardModel> {
    let Ok(remote) = Remote::open(context) else {
        return Vec::new();
    };
    let libraries = library_views(&remote).await.unwrap_or_default();
    let films = libraries
        .into_iter()
        .filter(|library| library.view.collection_type.as_deref() == Some("movies"));
    let mut found = Vec::new();
    for library in films.take(LIBRARIES_MOST) {
        let state = BrowseState {
            status_filter: Some("IsUnplayed".to_owned()),
            sort_by: by.to_owned(),
            sort_order: "Descending".to_owned(),
            ..BrowseState::default()
        };
        let intent = CardsIntentRemote::BrowseCards {
            library_id: library.view.id,
            state: Box::new(state),
            page_start: Some(0),
            image_sizes,
        };
        found.extend(cards(context, intent).await);
    }
    found
}

/// Les titres de la soirée. `long` : la main approche du bout, les films fleuves s'y ajoutent.
pub async fn time_budget(context: &CoreContext, ask: Ask) -> Result<Vec<Pick>, Refusal> {
    // Sans séance, un refus : une page vide dirait « rien à voir ».
    Remote::open(context)?;
    let Ask {
        mut suggested,
        long,
        image_sizes,
    } = ask;
    // Le même titre dans deux rangées de la page : une seule place.
    let mut known = std::collections::HashSet::new();
    suggested.retain(|id| known.insert(id.clone()));
    suggested.truncate(SUGGESTED_MOST);
    let watchlist = CardsIntentRemote::UserListCards {
        list: UserList::Watchlist,
        image_sizes,
    };
    let by_ids = CardsIntentRemote::CardsByIds {
        ids: suggested,
        image_sizes,
    };
    let ((resume, next_up), (watchlist, reco)) = join2(
        join2(
            cards(context, row(HomeRowKind::Resume, image_sizes)),
            cards(context, row(HomeRowKind::NextUp, image_sizes)),
        ),
        join2(cards(context, watchlist), cards(context, by_ids)),
    )
    .await;
    let suggested = picks_of(&reco, Source::Reco);
    let mut read = TimeBudgetCards {
        resume: &resume,
        next_up: &next_up,
        watchlist: &watchlist,
        ..TimeBudgetCards::default()
    };
    let known = picks(read, &suggested).len();
    let (library, long) = join2(
        async {
            match known < ENOUGH {
                true => unseen(context, "CommunityRating", image_sizes).await,
                false => Vec::new(),
            }
        },
        async {
            match long {
                true => unseen(context, "Runtime", image_sizes).await,
                false => Vec::new(),
            }
        },
    )
    .await;
    read.library = &library;
    read.long = &long;
    Ok(picks(read, &suggested))
}
