//! PARCOURIR depuis la recherche, en tuiles : les genres de la bibliothèque, chacun son image ; un genre ou un studio, tous
//! ses titres.
use std::future::Future;
use std::pin::Pin;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::direct::{BrowseTarget, search_browse, search_discover};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::jellyfin::models::MediaItem;
use crate::library::cards::image_url::CardImageSizes;
use crate::library::remote::card_model::CardOptions;
use crate::library::remote::cards::build_cards;
use crate::library::remote::fetch::{Remote, join_all};
use crate::library::wall::tile::{TitleTile, tiles};

/// Les genres montrés avant la première lettre.
const GENRES: usize = 12;
/// Leurs images, demandées ensemble.
const TOGETHER: usize = 4;

/// Un genre : son nom, ses titres, l'image d'un d'entre eux.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SearchGenre {
    pub name: String,
    pub count: f64,
    pub image: Option<String>,
}

/// Tous les titres d'un genre, d'un studio.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SearchBrowseScreen {
    pub total: f64,
    pub tiles: Vec<TitleTile>,
}

/// Le décor d'un titre de ce genre, tiré au sort par Jellyfin ; sans décor : rien, le nom suffit.
async fn image_of(context: &CoreContext, remote: &Remote, genre: &str, options: CardOptions) -> Option<String> {
    let query = [
        ("Genres", genre),
        ("Recursive", "true"),
        ("IncludeItemTypes", "Movie,Series"),
        ("HasBackdrop", "true"),
        ("SortBy", "Random"),
        ("Limit", "1"),
        ("EnableImageTypes", "Primary,Backdrop"),
        ("ImageTypeLimit", "1"),
        ("EnableTotalRecordCount", "false"),
    ];
    let items = remote.items(&remote.user_path("Items"), &query).await.ok()?;
    let card = build_cards(context, remote, items, options).await.into_iter().next()?;
    card.banner_url
}

pub async fn genres(context: &CoreContext, sizes: CardImageSizes) -> Result<Vec<SearchGenre>, Refusal> {
    let found = search_discover(context).await?;
    let mut genres: Vec<SearchGenre> = (found.get("genres").and_then(Value::as_array).into_iter().flatten())
        .filter_map(|genre| {
            Some(SearchGenre {
                name: genre.get("name")?.as_str()?.to_owned(),
                count: genre.get("count").and_then(Value::as_f64).unwrap_or(0.0),
                image: None,
            })
        })
        .take(GENRES)
        .collect();
    let remote = Remote::open(context)?;
    let options = CardOptions {
        image_sizes: Some(sizes),
        ..CardOptions::default()
    };
    for lot in genres.chunks_mut(TOGETHER) {
        type Reading<'a> = Pin<Box<dyn Future<Output = Option<String>> + 'a>>;
        let reading = lot
            .iter()
            .map(|genre| Box::pin(image_of(context, &remote, &genre.name, options)) as Reading<'_>);
        let images = join_all(reading.collect()).await;
        for (genre, image) in lot.iter_mut().zip(images) {
            genre.image = image;
        }
    }
    Ok(genres)
}

pub async fn browse(
    context: &CoreContext,
    target: &BrowseTarget,
    limit: usize,
    sizes: CardImageSizes,
) -> Result<SearchBrowseScreen, Refusal> {
    let page = search_browse(context, target, limit).await?;
    let remote = Remote::open(context)?;
    let options = CardOptions {
        image_sizes: Some(sizes),
        ..CardOptions::default()
    };
    let hits = page.get("items").and_then(Value::as_array).into_iter().flatten();
    let items: Vec<MediaItem> = (hits.filter_map(|hit| hit.get("item")))
        .filter_map(|item| serde_json::from_value(item.clone()).ok())
        .collect();
    let cards = build_cards(context, &remote, items, options).await;
    Ok(SearchBrowseScreen {
        total: page.get("total").and_then(Value::as_f64).unwrap_or(cards.len() as f64),
        tiles: tiles(&cards, sizes),
    })
}
