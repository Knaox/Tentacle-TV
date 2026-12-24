//! LE TITRE AU PROGRAMME : lu une fois par titre, avec son logo et son décor (ceux de la série pour un épisode)
//! ou, à défaut, son affiche.
use tentacle_client::{Client, LibraryAnswer, LibraryIntent, MediaItem, Refused, RemoteDataAnswer, RemoteDataIntent};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Program {
    pub title: String,
    /// L'épisode, ou l'année et la durée d'un film.
    pub line: String,
    pub backdrop: Option<String>,
    pub poster: Option<String>,
    pub logo: Option<String>,
}

/// La hauteur demandée du décor : 800 points de large au plus, sur un écran à deux points par point.
const BACKDROP: f64 = 900.0;
const POSTER: f64 = 900.0;
const LOGO: f64 = 320.0;

fn line(item: &MediaItem) -> String {
    if item.series_name.is_some() {
        let numbers = item.parent_index_number.zip(item.index_number);
        return match numbers {
            Some((season, episode)) => format!("S{season} E{episode} · {}", item.name),
            None => item.name.clone(),
        };
    }
    let year = item.production_year.map(|year| year.to_string());
    let minutes = item
        .run_time_ticks
        .map(|ticks| (ticks / 600_000_000) as i32)
        .filter(|m| *m > 0);
    let time = minutes.map(|minutes| match (minutes / 60, minutes % 60) {
        (0, minutes) => format!("{minutes} min"),
        (hours, minutes) => format!("{hours} h {minutes:02}"),
    });
    year.into_iter().chain(time).collect::<Vec<_>>().join(" · ")
}

/// Qui porte le logo : le titre, ou sa série.
fn logo_of(item: &MediaItem) -> Option<String> {
    let own = item.image_tags.as_ref().is_some_and(|tags| tags.contains_key("Logo"));
    if own {
        Some(item.id.clone())
    } else {
        item.parent_logo_item_id.clone().filter(|id| !id.is_empty())
    }
}

pub async fn load(client: Client, item_id: String) -> Result<Program, Refused> {
    let intent = LibraryIntent::RemoteData(RemoteDataIntent::Item { item_id });
    let LibraryAnswer::RemoteData(RemoteDataAnswer::Item(item)) = client.ask(intent).await? else {
        return Err(Refused::internal());
    };
    Ok(of(&client, &item).await)
}

/// Ce que la salle montre d'un titre déjà lu.
pub async fn of(client: &Client, item: &MediaItem) -> Program {
    let own = item.backdrop_image_tags.as_ref().is_some_and(|tags| !tags.is_empty());
    let decor = if own {
        Some(item.id.clone())
    } else {
        item.parent_backdrop_item_id.clone()
    };
    let backdrop = match decor {
        Some(id) => crate::art::address(client, &id, "Backdrop", BACKDROP).await,
        None => None,
    };
    let poster = match item.series_id.clone().unwrap_or_else(|| item.id.clone()) {
        id if backdrop.is_none() => crate::art::address(client, &id, "Primary", POSTER).await,
        _ => None,
    };
    let logo = match logo_of(item) {
        Some(id) => crate::art::address(client, &id, "Logo", LOGO).await,
        None => None,
    };
    Program {
        title: item.series_name.clone().unwrap_or_else(|| item.name.clone()),
        line: line(item),
        backdrop,
        poster,
        logo,
    }
}
