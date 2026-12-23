//! CE QU'IL FAUT AU RUBAN d'un titre : ses chapitres et ses planches de vignettes. Demandé une fois, et
//! seulement quand le ruban entre à l'écran.
use serde_json::json;
use tentacle_client::{
    Client, LibraryAnswer, LibraryIntent, MediaItem, PlaybackAddressAnswer, PlaybackAddressIntent, PlaybackAnswer,
    PlaybackIntent, PlaybackTrickplayFrame, Refused, RemoteDataAnswer, RemoteDataIntent, TrickplaySelection,
};
use tentacle_gpui_kit::ribbon::Grid;

const TICKS_PER_SECOND: f64 = 10_000_000.0;
/// La largeur de vignette visée (celle du moteur, `pickBestTrickplayWidth`).
const WIDTH: i64 = 320;

#[derive(Clone, Debug, PartialEq)]
pub struct Chapter {
    pub name: String,
    pub seconds: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReelData {
    pub seconds: f64,
    pub chapters: Vec<Chapter>,
    pub sheets: Option<Sheets>,
}

/// Les planches d'un titre : leur grille, leurs adresses, et de quoi demander la case d'un instant.
#[derive(Clone, Debug, PartialEq)]
pub struct Sheets {
    pub grid: Grid,
    pub urls: Vec<String>,
    pub selection: TrickplaySelection,
}

/// Les chapitres utiles : dans le film, dans l'ordre, et plus d'un (un seul couvre tout le film). PUR.
fn chapters(item: &MediaItem, seconds: f64) -> Vec<Chapter> {
    let mut chapters: Vec<Chapter> = (item.chapters.iter().flatten())
        .filter_map(|chapter| {
            Some(Chapter {
                name: chapter.name.clone().unwrap_or_default(),
                seconds: chapter.start_position_ticks? as f64 / TICKS_PER_SECOND,
            })
        })
        .filter(|chapter| chapter.seconds < seconds)
        .collect();
    chapters.sort_by(|a, b| a.seconds.total_cmp(&b.seconds));
    chapters.dedup_by(|a, b| a.seconds == b.seconds);
    if chapters.len() > 1 { chapters } else { Vec::new() }
}

/// La largeur de planches à lire, sa grille, et combien il y en a. PUR.
fn pick(item: &MediaItem, source: Option<&str>) -> Option<(TrickplaySelection, Grid, usize)> {
    let manifest = item.trickplay.as_ref()?;
    let (source_id, widths) = source
        .and_then(|id| manifest.get_key_value(id))
        .or_else(|| manifest.iter().next())?;
    let (width, info) = (widths.iter())
        .filter_map(|(width, info)| Some((width.parse::<i64>().ok()?, info)))
        .min_by_key(|(width, _)| (width - WIDTH).abs())?;
    let selection = serde_json::from_value(json!({
        "mediaSourceId": source_id,
        "width": width,
        "info": serde_json::to_value(info).ok()?,
    }))
    .ok()?;
    let positive = |value: Option<i32>| value.and_then(|v| u32::try_from(v).ok()).filter(|v| *v > 0);
    let grid = Grid {
        columns: positive(info.tile_width)?,
        rows: positive(info.tile_height)?,
        count: positive(info.thumbnail_count)?,
    };
    let sheets = grid.count.div_ceil(grid.columns * grid.rows) as usize;
    Some((selection, grid, sheets))
}

async fn address(client: &Client, intent: PlaybackAddressIntent) -> Option<PlaybackAddressAnswer> {
    match client.ask(PlaybackIntent::Address(Box::new(intent))).await.ok()? {
        PlaybackAnswer::Address(answer) => Some(*answer),
        _ => None,
    }
}

/// Tout ce que le ruban demande, pour la version `source` du titre.
pub async fn load(client: Client, item_id: String, source: Option<String>) -> Result<ReelData, Refused> {
    let intent = RemoteDataIntent::Item {
        item_id: item_id.clone(),
    };
    let item = match client.ask(LibraryIntent::RemoteData(intent)).await? {
        LibraryAnswer::RemoteData(RemoteDataAnswer::Item(item)) => item,
        _ => return Err(Refused::internal()),
    };
    let seconds = item.run_time_ticks.unwrap_or(0) as f64 / TICKS_PER_SECOND;
    let mut data = ReelData {
        seconds,
        chapters: chapters(&item, seconds),
        sheets: None,
    };
    if let Some((selection, grid, count)) = pick(&item, source.as_deref()) {
        let mut urls = Vec::with_capacity(count);
        for index in 0..count {
            let intent = PlaybackAddressIntent::TrickplayTileUrl {
                item_id: item_id.clone(),
                media_source_id: selection.media_source_id.clone(),
                width: selection.width,
                tile_index: index as f64,
            };
            if let Some(PlaybackAddressAnswer::TrickplayTileUrl(url)) = address(&client, intent).await {
                urls.push(url);
            }
        }
        // Une planche sans adresse décalerait toutes les suivantes.
        if urls.len() == count && urls.iter().all(|url| !url.is_empty()) {
            data.sheets = Some(Sheets { grid, urls, selection });
        }
    }
    Ok(data)
}

/// La case de la planche pour un instant du titre.
pub async fn frame(
    client: Client,
    item_id: String,
    selection: TrickplaySelection,
    seconds: f64,
) -> Option<PlaybackTrickplayFrame> {
    let intent = PlaybackAddressIntent::TrickplayFrame {
        item_id,
        selection,
        position_ms: seconds * 1000.0,
    };
    match address(&client, intent).await? {
        PlaybackAddressAnswer::TrickplayFrame(frame) => Some(frame),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(value: serde_json::Value) -> MediaItem {
        serde_json::from_value(value).expect("un titre")
    }

    #[test]
    fn chapters_stay_inside_the_film_and_one_alone_says_nothing() {
        let at = |seconds: i64, name: &str| json!({ "Name": name, "StartPositionTicks": seconds * 10_000_000 });
        let film = item(json!({ "Id": "a", "Name": "A", "Type": "Movie",
            "Chapters": [at(60, "B"), at(0, "A"), at(60, "B bis"), at(900, "hors")] }));
        let found = chapters(&film, 600.0);
        assert_eq!(
            found.iter().map(|chapter| chapter.name.as_str()).collect::<Vec<_>>(),
            ["A", "B"]
        );
        let lone = item(json!({ "Id": "a", "Name": "A", "Type": "Movie", "Chapters": [at(0, "A")] }));
        assert!(chapters(&lone, 600.0).is_empty() && chapters(&item(json!({ "Id": "a" })), 1.0).is_empty());
    }

    #[test]
    fn the_sheets_closest_to_the_wanted_width_are_read() {
        let info = |width: i32| {
            json!({ "Width": width, "Height": 180, "TileWidth": 10, "TileHeight": 10,
                "ThumbnailCount": 101, "Interval": 10_000, "Bandwidth": 1 })
        };
        let film = item(json!({ "Id": "a", "Name": "A", "Type": "Movie",
            "Trickplay": { "s1": { "160": info(160), "320": info(320) } } }));
        let (selection, grid, sheets) = pick(&film, Some("s2")).expect("des planches");
        assert_eq!(
            (selection.width, selection.media_source_id.as_str(), sheets),
            (320.0, "s1", 2)
        );
        assert_eq!((grid.columns, grid.rows, grid.count), (10, 10, 101));
    }
}
