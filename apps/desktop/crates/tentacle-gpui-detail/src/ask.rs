//! Les DEMANDES de la fiche au moteur : une fonction par réponse, typée ; un refus est un code.
use tentacle_client::{
    CardImageSizes, CardModel, CardsAnswerRemote, CardsIntentRemote, Client, DiscoveryAnswer, DiscoveryIntent,
    DiscoveryRecoAnswer, DiscoveryRecoIntent, DiscoveryTrailersAnswer, DiscoveryTrailersIntent, FicheAnswer, FicheCard,
    FicheIntent, FicheRow, FicheTrailers, FicheView, LibraryAnswer, LibraryIntent, PersonView, PersonalAnswer,
    PersonalIdentity, PersonalIntent, Refused, RemoteDataAnswer, RemoteDataIntent, SeriesPlayPill, SeriesPlayTarget,
    TrailerPlayable, UserDataToggle,
};

/// Le modèle de la fiche d'un titre (`library.ficheView`).
pub async fn fiche_view(client: Client, item_id: String) -> Result<FicheView, Refused> {
    match client
        .ask(LibraryIntent::Fiche(FicheIntent::FicheView { item_id }))
        .await?
    {
        LibraryAnswer::Fiche(FicheAnswer::FicheView(view)) => Ok(*view),
        _ => Err(Refused::internal()),
    }
}

/// Une rangée de la fiche, en cartes prêtes à afficher (`library.ficheRow`).
pub async fn fiche_row(client: Client, row: FicheRow) -> Result<Vec<FicheCard>, Refused> {
    match client.ask(LibraryIntent::Fiche(FicheIntent::FicheRow { row })).await? {
        LibraryAnswer::Fiche(FicheAnswer::FicheRow(cards)) => Ok(cards),
        _ => Err(Refused::internal()),
    }
}

/// Ce que « Lecture » lance pour une série : l'épisode que le moteur désigne et ce que dit la pilule.
#[derive(Clone, Debug, PartialEq)]
pub struct SeriesPlay {
    pub episode_id: String,
    pub pill: SeriesPlayPill,
}

/// `library.seriesWatch` ; `None` : rien à lire (série vue en entier, ou sans épisode).
pub async fn series_play(client: Client, series_id: String) -> Result<Option<SeriesPlay>, Refused> {
    match client
        .ask(LibraryIntent::RemoteData(RemoteDataIntent::SeriesWatch { series_id }))
        .await?
    {
        LibraryAnswer::RemoteData(RemoteDataAnswer::SeriesWatch(view)) => Ok(match view.state.target {
            // Le web ne propose rien à lire sur une série vue en entier (`watchState.type === "completed"`).
            SeriesPlayTarget::Episode { episode_id } => Some(SeriesPlay {
                episode_id,
                pill: view.pill,
            }),
            SeriesPlayTarget::Rewatch { .. } | SeriesPlayTarget::Detail => None,
        }),
        _ => Err(Refused::internal()),
    }
}

/// Pose ou retire une donnée du compte sur un titre (`library.setUserData`).
pub async fn set_user_data(client: Client, toggle: UserDataToggle, item_id: String, on: bool) -> Result<(), Refused> {
    client
        .ask(LibraryIntent::RemoteData(RemoteDataIntent::SetUserData {
            toggle,
            item_id,
            on,
        }))
        .await
        .map(|_| ())
}

/// La note du compte sur ce titre (1 à 10), s'il l'a noté (`library.myRatings`).
pub async fn my_score(client: Client, identity: PersonalIdentity) -> Result<Option<f64>, Refused> {
    match client
        .ask(LibraryIntent::Personal(PersonalIntent::MyRatings {}))
        .await?
    {
        LibraryAnswer::Personal(PersonalAnswer::MyRatings(rows)) => Ok(rows
            .into_iter()
            .find(|row| {
                row.media_type == identity.media_type
                    && row.tmdb_id == identity.tmdb_id
                    && row.season_number == 0.0
                    && row.episode_number == 0.0
            })
            .map(|row| row.score)),
        _ => Err(Refused::internal()),
    }
}

/// Pose (`Some`) ou retire (`None`) la note du compte (`library.rateItem`, `deleteRating`).
pub async fn rate(
    client: Client,
    identity: PersonalIdentity,
    score: Option<f64>,
    item_id: String,
) -> Result<(), Refused> {
    let intent = match score {
        Some(score) => PersonalIntent::RateItem {
            identity,
            score,
            jellyfin_item_id: Some(item_id),
        },
        None => PersonalIntent::DeleteRating { identity },
    };
    client.ask(LibraryIntent::Personal(intent)).await.map(|_| ())
}

/// Les bandes-annonces d'un titre et ce que lance le bouton de sa fiche (`discovery.ficheTrailers`).
pub async fn fiche_trailers(client: Client, item_id: String, lang: String) -> Result<FicheTrailers, Refused> {
    let intent = DiscoveryIntent::Trailers(DiscoveryTrailersIntent::FicheTrailers {
        item_id,
        lang: Some(lang),
        // Ce que le bureau lit (`useWebTrailerPlatform`) : la locale par le lecteur (`/watch/<id>`), les
        // vidéos en ligne par la visionneuse du lecteur (`player::OpenTrailer`), sinon le navigateur.
        playable: vec![
            TrailerPlayable::Local,
            TrailerPlayable::Youtube,
            TrailerPlayable::Dailymotion,
        ],
    });
    match client.ask(intent).await? {
        DiscoveryAnswer::Trailers(DiscoveryTrailersAnswer::FicheTrailers(trailers)) => Ok(trailers),
        _ => Err(Refused::internal()),
    }
}

/// La page d'une personne, prête à afficher (`library.personView`).
pub async fn person_view(client: Client, person_id: String) -> Result<PersonView, Refused> {
    match client
        .ask(LibraryIntent::Fiche(FicheIntent::PersonView { person_id }))
        .await?
    {
        LibraryAnswer::Fiche(FicheAnswer::PersonView(view)) => Ok(*view),
        _ => Err(Refused::internal()),
    }
}

/// La personne est-elle aimée ? Son identifiant chez le serveur si oui (`discovery.personLiked`).
pub async fn person_liked(client: Client, name: String) -> Result<Option<f64>, Refused> {
    match client
        .ask(DiscoveryIntent::Reco(DiscoveryRecoIntent::PersonLiked { name }))
        .await?
    {
        DiscoveryAnswer::Reco(DiscoveryRecoAnswer::PersonLiked(id)) => Ok(id),
        _ => Err(Refused::internal()),
    }
}

/// Aime (`liked` : `None`) ou n'aime plus (`Some(identifiant)`) une personne.
pub async fn toggle_person_like(client: Client, name: String, liked: Option<f64>) -> Result<(), Refused> {
    let intent = match liked {
        Some(person_id) => DiscoveryRecoIntent::UnlikePerson { person_id },
        None => DiscoveryRecoIntent::LikePerson { name, person_id: None },
    };
    client.ask(DiscoveryIntent::Reco(intent)).await.map(|_| ())
}

/// Les tailles d'image d'une rangée de cartes (`ROW_IMAGES` du web).
const ROW_IMAGES: CardImageSizes = CardImageSizes {
    poster_height: 450,
    banner_height: 400,
    logo_height: tentacle_gpui_kit::title_logo::FILE_HEIGHT,
    quality: Some(90),
};

/// Une rangée de TITRES de la fiche, en cartes du kit.
#[derive(Clone, Debug, Hash)]
pub enum Related {
    /// « Titres similaires ».
    Similar { item_id: String },
    /// « Contenu de la collection ».
    Collection { box_set_id: String },
    /// « Fait partie de » : les collections qui contiennent ce titre (Jellyfin 12.0+).
    IncludedIn { item_id: String },
}

/// Les titres d'une rangée (`library.similar`, `library.collectionItems`), rendus en cartes
/// (`library.cardModels` : marqueurs, images, qualité — le modèle de toutes les cartes).
pub async fn related_cards(client: Client, related: Related) -> Result<Vec<CardModel>, Refused> {
    let intent = match related {
        Related::Similar { item_id } => RemoteDataIntent::Similar {
            item_id,
            parent_id: None,
        },
        Related::Collection { box_set_id } => RemoteDataIntent::CollectionItems { box_set_id },
        Related::IncludedIn { item_id } => RemoteDataIntent::IncludedIn { item_id },
    };
    let items = match client.ask(LibraryIntent::RemoteData(intent)).await? {
        LibraryAnswer::RemoteData(
            RemoteDataAnswer::Similar(items)
            | RemoteDataAnswer::CollectionItems(items)
            | RemoteDataAnswer::IncludedIn(items),
        ) => items,
        _ => return Err(Refused::internal()),
    };
    if items.is_empty() {
        return Ok(Vec::new());
    }
    let cards = CardsIntentRemote::CardModels {
        items,
        rating_scope: None,
        poster_mode: None,
        image_sizes: Some(ROW_IMAGES),
    };
    match client.ask(LibraryIntent::RemoteCards(cards)).await? {
        LibraryAnswer::RemoteCards(CardsAnswerRemote::CardModels(models)) => Ok(models),
        _ => Err(Refused::internal()),
    }
}

/// La règle du rappel « Vous ne voyez pas les bandes-annonces ? » (REC-3) ; un refus : pas de rappel.
pub async fn trailer_hint(client: Client, item_type: String, trailer_visible: bool) -> bool {
    let intent = DiscoveryIntent::Trailers(DiscoveryTrailersIntent::TrailerHint {
        item_type,
        trailer_visible,
    });
    matches!(
        client.ask(intent).await,
        Ok(DiscoveryAnswer::Trailers(DiscoveryTrailersAnswer::TrailerHint(true)))
    )
}

/// Masque (ou réaffiche) le rappel pour de bon : préférence du COMPTE (`trailerHelp`).
pub async fn set_trailer_hint(client: Client, dismissed: bool) {
    let intent = tentacle_client::AccountPrefsIntent::SetHint {
        hint: "trailerHelp".to_owned(),
        dismissed,
        mark: None,
    };
    let _ = client.ask(tentacle_client::AccountsIntent::Prefs(intent)).await;
}

/// La saga d'un film (`library.ficheSaga`), ses volets rendus en cartes du kit ; `None` : pas de rangée.
pub async fn fiche_saga(
    client: Client,
    collection_id: i64,
    current_id: String,
) -> Result<Option<(tentacle_client::FicheSagaView, Vec<CardModel>)>, Refused> {
    // La langue de l'interface : les volets absents que les extensions savent donner, dans celle-ci.
    let intent = FicheIntent::FicheSaga {
        collection_id,
        current_id,
        lang: Some(tentacle_gpui_kit::i18n::current_lang().code().to_owned()),
        // Le kit dessine ses propres cartes.
        image_sizes: None,
    };
    let Some(saga) = (match client.ask(LibraryIntent::Fiche(intent)).await? {
        LibraryAnswer::Fiche(FicheAnswer::FicheSaga(saga)) => saga,
        _ => return Err(Refused::internal()),
    }) else {
        return Ok(None);
    };
    let items = saga.entries.iter().map(|entry| entry.item.clone()).collect();
    let cards = CardsIntentRemote::CardModels {
        items,
        rating_scope: None,
        poster_mode: None,
        image_sizes: Some(ROW_IMAGES),
    };
    match client.ask(LibraryIntent::RemoteCards(cards)).await? {
        LibraryAnswer::RemoteCards(CardsAnswerRemote::CardModels(models)) => Ok(Some((saga, models))),
        _ => Err(Refused::internal()),
    }
}
