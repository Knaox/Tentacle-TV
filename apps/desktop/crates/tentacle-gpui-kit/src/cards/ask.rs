//! Ce que les cartes DEMANDENT au moteur — une fonction par demande, typée. Aucune règle ici : la
//! demande part telle quelle, la réponse revient telle que le moteur l'a montée.
use tentacle_client::{
    CardOverlay, CardOverlayAsk, CardOverlayInput, CardsAnswer, CardsIntent, Client, DeviceIndex, LibraryAnswer,
    LibraryIntent, OfflineAnswer, OfflineEngineAnswer, OfflineEngineIntent, OfflineIntent, PersonalAnswer,
    PersonalIdentity, PersonalIntent, RatingEntry, Refused, RemoteDataAnswer, RemoteDataIntent, UserDataToggle,
};

/// Le survol de chaque carte demandée (`cardOverlay`), dans l'ordre.
pub async fn card_overlays(client: &Client, cards: Vec<CardOverlayInput>) -> Result<Vec<CardOverlay>, Refused> {
    let cards = cards
        .into_iter()
        .map(|card| CardOverlayAsk { card, states: None })
        .collect();
    match client
        .ask(LibraryIntent::Cards(CardsIntent::CardOverlay { cards }))
        .await?
    {
        LibraryAnswer::Cards(CardsAnswer::CardOverlay(views)) => {
            Ok(views.into_iter().map(|view| view.overlay).collect())
        }
        _ => Err(Refused::internal()),
    }
}

/// Ce que l'appareil garde (la liste du moteur hors ligne, indexée par sa règle `DeviceIndex`) ; `None` :
/// le moteur hors ligne n'a pas répondu (fermé, profil).
pub async fn device_index(client: &Client) -> Option<DeviceIndex> {
    let intent = OfflineIntent::Engine(Box::new(OfflineEngineIntent::List));
    match client.ask(intent).await.ok()? {
        OfflineAnswer::Engine(answer) => match *answer {
            OfflineEngineAnswer::List(entries) => Some(DeviceIndex::of(&entries)),
            _ => None,
        },
        _ => None,
    }
}

/// Pose ou retire Ma liste, le favori ou le « vu » d'un titre.
pub async fn set_user_data(client: &Client, toggle: UserDataToggle, item_id: &str, on: bool) -> Result<(), Refused> {
    let intent = RemoteDataIntent::SetUserData {
        toggle,
        item_id: item_id.to_owned(),
        on,
    };
    match client.ask(LibraryIntent::RemoteData(intent)).await? {
        LibraryAnswer::RemoteData(RemoteDataAnswer::SetUserData(_)) => Ok(()),
        _ => Err(Refused::internal()),
    }
}

async fn personal(client: &Client, intent: PersonalIntent) -> Option<PersonalAnswer> {
    match client.ask(LibraryIntent::Personal(intent)).await.ok()? {
        LibraryAnswer::Personal(answer) => Some(answer),
        _ => None,
    }
}

/// Les notes personnelles du compte (`myRatings`) ; `None` : la porte a refusé.
pub async fn my_ratings(client: &Client) -> Option<Vec<RatingEntry>> {
    match personal(client, PersonalIntent::MyRatings {}).await? {
        PersonalAnswer::MyRatings(rows) => Some(rows),
        _ => None,
    }
}

/// Pose ou remplace la note d'un titre (1..10) ; rend la note gardée.
pub async fn rate_item(
    client: &Client,
    identity: PersonalIdentity,
    score: f64,
    jellyfin_item_id: String,
) -> Option<RatingEntry> {
    let intent = PersonalIntent::RateItem {
        identity,
        score,
        jellyfin_item_id: Some(jellyfin_item_id),
    };
    match personal(client, intent).await? {
        PersonalAnswer::RateItem(entry) => Some(entry),
        _ => None,
    }
}

/// Retire la note d'un titre ; `false` : la porte a refusé.
pub async fn delete_rating(client: &Client, identity: PersonalIdentity) -> bool {
    matches!(
        personal(client, PersonalIntent::DeleteRating { identity }).await,
        Some(PersonalAnswer::DeleteRating(true))
    )
}

/// Ce que « Lire » d'une SÉRIE lance (`PosterTile`) : l'épisode entamé ou le premier non vu ; une
/// série vue en entier (ou sans épisode) ouvre sa fiche. `resume` : « Reprendre » plutôt que « Lire ».
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeriesCardPlay {
    pub episode_id: Option<String>,
    pub resume: bool,
}

/// L'état de visionnage d'une série (`library.seriesWatch`) ; `None` : la porte a refusé.
pub async fn series_play(client: &Client, series_id: &str) -> Option<SeriesCardPlay> {
    let intent = RemoteDataIntent::SeriesWatch {
        series_id: series_id.to_owned(),
    };
    match client.ask(LibraryIntent::RemoteData(intent)).await.ok()? {
        LibraryAnswer::RemoteData(RemoteDataAnswer::SeriesWatch(view)) => Some(SeriesCardPlay {
            episode_id: match view.state.target {
                tentacle_client::SeriesPlayTarget::Episode { episode_id } => Some(episode_id),
                _ => None,
            },
            resume: view.pill.resume,
        }),
        _ => None,
    }
}
