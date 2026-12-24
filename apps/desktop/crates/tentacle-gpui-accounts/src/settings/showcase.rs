//! LES VRAIES AFFICHES des réglages : celles de la bibliothèque du compte, demandées UNE fois au moteur
//! (`whatsNewMedia`, complété des derniers ajouts). « Quand un film est à l'écran » les propose à l'essai,
//! « Intros, résumés et génériques » tire son ruban d'un de leurs décors.
use tentacle_client::{
    CardImageSizes, CardsAnswerRemote, CardsIntentRemote, Client, HomeRowKind, LibraryAnswer, LibraryIntent,
    WhatsNewAnswer, WhatsNewIntent, WhatsNewScenePoster,
};
use tentacle_gpui_kit::engine::Refused;
use tentacle_gpui_kit::title_logo;

/// Ce que l'écran montre au plus.
const MOST: usize = 8;

/// Les tailles des images demandées pour les derniers ajouts (une affiche de 110 points, un décor réduit).
const IMAGES: CardImageSizes = CardImageSizes {
    poster_height: 450,
    banner_height: 400,
    logo_height: title_logo::FILE_HEIGHT,
    quality: Some(85),
};

pub async fn read_showcase(client: Client) -> Result<Vec<WhatsNewScenePoster>, Refused> {
    let intent = LibraryIntent::WhatsNew(WhatsNewIntent::Media {});
    let LibraryAnswer::WhatsNew(WhatsNewAnswer::Media(media)) = client.ask(intent).await? else {
        return Err(Refused::internal());
    };
    let mut found = distinct(media.posters);
    // Un compte neuf n'a presque rien à la une : les derniers ajouts complètent la rangée.
    if found.len() < MOST {
        for (library, _) in super::track_names::read_libraries(client.clone())
            .await
            .unwrap_or_default()
        {
            found.extend(latest(&client, library).await);
            found = distinct(found);
            if found.len() == MOST {
                break;
            }
        }
    }
    Ok(found)
}

/// Les derniers ajouts d'une bibliothèque ; rien si elle ne répond pas.
async fn latest(client: &Client, library: String) -> Vec<WhatsNewScenePoster> {
    let intent = CardsIntentRemote::HomeRowCards {
        row: HomeRowKind::Latest,
        parent_id: Some(library),
        collection_type: None,
        data_saver: None,
        image_sizes: Some(IMAGES),
    };
    let Ok(LibraryAnswer::RemoteCards(CardsAnswerRemote::HomeRowCards(cards))) =
        client.ask(LibraryIntent::RemoteCards(intent)).await
    else {
        return Vec::new();
    };
    let posters = cards.into_iter().filter_map(|card| {
        Some(WhatsNewScenePoster {
            url: card.poster_url?,
            id: card.item.series_id.unwrap_or(card.item.id),
            title: card.item.series_name.unwrap_or(card.item.name),
            year: card.item.production_year,
            rating: card.item.community_rating,
            progress: None,
            backdrop_url: card.banner_url,
        })
    });
    posters.collect()
}

/// Un titre une seule fois (il peut être « à reprendre » et « récent »), huit au plus. PUR.
fn distinct(posters: Vec<WhatsNewScenePoster>) -> Vec<WhatsNewScenePoster> {
    let mut kept: Vec<WhatsNewScenePoster> = Vec::new();
    for poster in posters {
        if kept.len() < MOST && !kept.iter().any(|known| known.id == poster.id) {
            kept.push(poster);
        }
    }
    kept
}

/// Le titre dont le décor fait le ruban d'exemple : le premier qui en a un.
pub fn ribbon_title(posters: &[WhatsNewScenePoster]) -> Option<&WhatsNewScenePoster> {
    posters.iter().find(|poster| poster.backdrop_url.is_some())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn poster(id: &str, backdrop: Option<&str>) -> WhatsNewScenePoster {
        WhatsNewScenePoster {
            id: id.to_owned(),
            title: id.to_owned(),
            year: None,
            rating: None,
            url: format!("/{id}"),
            progress: None,
            backdrop_url: backdrop.map(str::to_owned),
        }
    }

    #[test]
    fn a_title_shows_once_and_no_more_than_eight() {
        let ids = ["a", "b", "a", "c", "d", "e", "f", "g", "h", "i"];
        let kept = distinct(ids.iter().map(|id| poster(id, None)).collect());
        let kept: Vec<&str> = kept.iter().map(|poster| poster.id.as_str()).collect();
        assert_eq!(kept, ["a", "b", "c", "d", "e", "f", "g", "h"]);
    }

    #[test]
    fn the_sample_ribbon_needs_a_backdrop() {
        let posters = [poster("a", None), poster("b", Some("/b.jpg"))];
        assert_eq!(ribbon_title(&posters).map(|poster| poster.id.as_str()), Some("b"));
        assert!(ribbon_title(&posters[..1]).is_none());
    }
}
