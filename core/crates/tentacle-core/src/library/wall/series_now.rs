//! LA SÉRIE EN COURS d'une bibliothèque de séries : la série, et sa saison autour de l'épisode où l'on en est. Rien en
//! cours : une série tirée au sort (la bannière d'une bibliothèque, une heure la même).
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::tile::minutes_of;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::jellyfin::models::MediaItem;
use crate::library::cards::image_url::CardImageSizes;
use crate::library::catalog::query::{CatalogFields, CatalogFilters};
use crate::library::remote::card_model::{CardModel, CardOptions, CardResumeFrame};
use crate::library::remote::cards::build_cards;
use crate::library::remote::cards_door::by_ids;
use crate::library::remote::fetch::Remote;
use crate::library::remote::home_resume::known_frame;
use crate::library::remote::libraries::catalog;
use crate::library::remote::{banner, detail, home};

/// Les épisodes montrés, celui où l'on en est compris.
const SHOWN: usize = 4;
/// Combien de séries commencées on regarde avant de tirer au sort.
const CANDIDATES: usize = 6;
/// Un épisode dont on ne sait pas la durée.
const EPISODE_MINUTES: f64 = 40.0;

/// Un épisode de la saison en cours.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SeriesNowEpisode {
    pub id: String,
    /// « 3. Llamigos ».
    pub title: String,
    pub image: Option<String>,
    pub minutes: f64,
    /// La part vue, 0 à 1 ; vu : 1.
    pub seen: f64,
    /// Celui où l'on en est.
    pub current: bool,
    /// L'instant où l'on s'est arrêté, s'il est entamé et qu'il a des planches.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub frame: Option<CardResumeFrame>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SeriesNow {
    pub card: Box<CardModel>,
    /// Vide : la série n'est pas commencée.
    pub episodes: Vec<SeriesNowEpisode>,
}

/// Les épisodes à montrer autour du rang `at` : deux avant lui, un après, `SHOWN` si la saison les a. PUR.
fn window_around(count: usize, at: usize) -> std::ops::Range<usize> {
    let from = at.saturating_sub(SHOWN - 2).min(count.saturating_sub(SHOWN));
    from..(from + SHOWN).min(count)
}

/// Un épisode, tel que son ruban le montre. PUR.
fn episode_of(card: &CardModel, current: &str, frame: Option<CardResumeFrame>) -> SeriesNowEpisode {
    let item = &card.item;
    let watched = item.user_data.as_ref().is_some_and(|data| data.played == Some(true));
    let number = item
        .index_number
        .map(|number| format!("{number}. "))
        .unwrap_or_default();
    SeriesNowEpisode {
        title: format!("{number}{}", item.name),
        image: card.banner_url.clone().or_else(|| card.poster_url.clone()),
        minutes: minutes_of(item.run_time_ticks).unwrap_or(EPISODE_MINUTES),
        seen: if watched { 1.0 } else { card.progress_percent / 100.0 },
        current: item.id == current,
        frame: frame.filter(|_| !watched),
        id: item.id.clone(),
    }
}

async fn episodes(
    context: &CoreContext,
    remote: &Remote,
    current: &str,
    options: CardOptions,
) -> Option<Vec<SeriesNowEpisode>> {
    let episode = detail::item(remote, current).await.ok()?;
    let (series, season) = (episode.series_id.as_deref()?, episode.season_id.as_deref()?);
    let items = detail::season_episodes(remote, series, season, Default::default())
        .await
        .ok()?;
    let at = items.iter().position(|item| item.id == current)?;
    let shown = items[window_around(items.len(), at)].to_vec();
    let cards = build_cards(context, remote, shown, options).await;
    // Les reprises viennent d'être lues (`going_on`), planches comprises : rien de plus ne se demande.
    let of = |card: &CardModel| episode_of(card, current, known_frame(remote, &card.item));
    Some(cards.iter().map(of).collect())
}

/// Un épisode par série, dans l'ordre reçu. PUR.
fn one_per_series(items: impl IntoIterator<Item = MediaItem>) -> Vec<MediaItem> {
    let mut found: Vec<MediaItem> = Vec::new();
    for item in items
        .into_iter()
        .filter(|item| item.r#type == "Episode" && item.series_id.is_some())
    {
        if found.iter().all(|known| known.series_id != item.series_id) {
            found.push(item);
        }
    }
    found.truncate(CANDIDATES);
    found
}

/// Les épisodes où l'on en est, toutes bibliothèques confondues : les reprises, puis les prochains.
async fn going_on(remote: &Remote) -> Vec<MediaItem> {
    let resumed = home::resume(remote).await.unwrap_or_default();
    let next = home::next_up(remote, false).await.unwrap_or_default();
    one_per_series(resumed.into_iter().chain(next))
}

/// Cette série est-elle de cette bibliothèque ? Jellyfin ne dit pas d'où vient un épisode : on y cherche son nom.
async fn lives_here(remote: &Remote, library: &str, episode: &MediaItem) -> bool {
    let filters = CatalogFilters {
        search_term: episode.series_name.clone(),
        fields: Some(CatalogFields::Grid),
        ..CatalogFilters::default()
    };
    let page = catalog(remote, library, &filters, Some(0)).await;
    page.is_ok_and(|page| {
        page.items
            .iter()
            .any(|item| Some(&item.id) == episode.series_id.as_ref())
    })
}

async fn whole(context: &CoreContext, remote: &Remote, id: String, options: CardOptions) -> Option<CardModel> {
    let items = by_ids(remote, &[id]).await.ok()?;
    build_cards(context, remote, items, options).await.into_iter().next()
}

/// La série en cours de cette bibliothèque, sinon une série tirée au sort ; `None` : elle n'en a pas.
pub async fn series_now(
    context: &CoreContext,
    library: &str,
    sizes: Option<CardImageSizes>,
) -> Result<Option<SeriesNow>, Refusal> {
    let remote = Remote::open(context)?;
    let options = CardOptions {
        image_sizes: sizes,
        ..CardOptions::default()
    };
    for episode in going_on(&remote).await {
        if !lives_here(&remote, library, &episode).await {
            continue;
        }
        let series = episode.series_id.clone().unwrap_or_default();
        if let Some(card) = whole(context, &remote, series, options).await {
            let episodes = episodes(context, &remote, &episode.id, options)
                .await
                .unwrap_or_default();
            return Ok(Some(SeriesNow {
                card: Box::new(card),
                episodes,
            }));
        }
    }
    let Some(drawn) = banner::banner_item(&remote, library).await? else {
        return Ok(None);
    };
    Ok(whole(context, &remote, drawn.id, options).await.map(|card| SeriesNow {
        card: Box::new(card),
        episodes: Vec::new(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_season_shows_where_one_is_and_what_comes_next() {
        assert_eq!(window_around(3, 2), 0..3);
        assert_eq!(window_around(10, 0), 0..4);
        assert_eq!(window_around(10, 5), 3..7);
        assert_eq!(window_around(10, 9), 6..10);
        assert_eq!(window_around(0, 0), 0..0);
    }

    #[test]
    fn the_episode_one_is_watching_shows_where_it_stopped() {
        use serde_json::{Value, json};

        use crate::host::testing::TestHost;
        use crate::library::remote::tests::{ask, ok, param, path_of};
        let host = TestHost::with_direct_session();
        host.http.handle(|request| {
            // Les planches ne viennent que des reprises : la saison ne les demande pas.
            let episode = |id: &str, number: i32, at: i64, sheets: bool| -> Value {
                let plates = json!({ "m": { "320": { "Width": 320, "Height": 180, "TileWidth": 10, "TileHeight": 10,
                    "ThumbnailCount": 200, "Interval": 10000, "Bandwidth": 0 } } });
                json!({ "Id": id, "Name": id, "Type": "Episode", "SeriesId": "s1", "SeriesName": "Série",
                    "SeasonId": "sa1", "IndexNumber": number, "MediaSources": [{ "Id": "m" }],
                    "Trickplay": if sheets { plates } else { Value::Null }, "RunTimeTicks": 18_000_000_000_i64,
                    "UserData": { "Played": false, "PlaybackPositionTicks": at } })
            };
            let list = |items: Vec<Value>| ok(json!({ "TotalRecordCount": items.len(), "Items": items }));
            let path = path_of(&request.url);
            if path.ends_with("/Items/Resume") {
                return list(vec![episode("e2", 2, 250_000_000, true)]);
            }
            if path.starts_with("/Shows/s1/Episodes") {
                return list(vec![episode("e1", 1, 0, false), episode("e2", 2, 250_000_000, false)]);
            }
            if path.ends_with("/Items/e2") {
                return ok(episode("e2", 2, 250_000_000, false));
            }
            // Une série sans épisode ne se montre pas : elle dit les siens.
            let series = json!({ "Id": "s1", "Name": "Série", "Type": "Series", "RecursiveItemCount": 2 });
            let wanted = param(&request.url, "Ids").is_some() || param(&request.url, "ParentId").is_some();
            list(if wanted { vec![series] } else { Vec::new() })
        });
        let reply = ask(&host, json!({ "type": "wallSeriesNow", "libraryId": "series" }));
        let episodes = reply["data"]["episodes"]
            .as_array()
            .unwrap_or_else(|| panic!("pas de série en cours : {reply}, après {:#?}", host.http.urls()));
        assert_eq!(episodes.len(), 2, "{reply}");
        assert!(episodes[0].get("frame").is_none());
        let frame = &episodes[1]["frame"];
        assert!(
            frame["url"]
                .as_str()
                .is_some_and(|url| url.contains("/Videos/e2/Trickplay/320/0.jpg")),
            "{reply}"
        );
        assert_eq!(frame["col"].as_f64(), Some(2.0));
    }

    #[test]
    fn a_series_counts_once_and_a_film_never() {
        let item = |id: &str, kind: &str, series: Option<&str>| MediaItem {
            id: id.to_owned(),
            r#type: kind.to_owned(),
            series_id: series.map(str::to_owned),
            ..MediaItem::default()
        };
        let found = one_per_series([
            item("e1", "Episode", Some("s1")),
            item("f", "Movie", None),
            item("e2", "Episode", Some("s1")),
            item("e3", "Episode", Some("s2")),
        ]);
        let ids: Vec<&str> = found.iter().map(|item| item.id.as_str()).collect();
        assert_eq!(ids, ["e1", "e3"]);
    }
}
