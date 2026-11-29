//! Les modèles lisent ce que Jellyfin rend, avec tolérance, et le rendent
//! dans la même forme.

use serde_json::{Value, json};

use super::*;

/// Un film tel que `/Items` le rend (champs utiles à une carte et à une fiche).
fn movie() -> Value {
    json!({
        "Id": "f0a1", "Name": "Le Voyage", "Type": "Movie", "ServerId": "inconnu-d-ici",
        "OriginalTitle": "The Journey", "ProductionYear": 2019, "CommunityRating": 7.538,
        "RunTimeTicks": 71_400_000_000_i64, "Genres": ["Drame", "Aventure"],
        "ImageTags": { "Primary": "p1", "Logo": "l1" }, "BackdropImageTags": ["b1"],
        "ProviderIds": { "Tmdb": "603", "Imdb": "tt0133093" },
        "UserData": {
            "PlaybackPositionTicks": 12_000_000_000_i64, "PlayCount": 1, "IsFavorite": true,
            "Played": false, "Likes": null, "PlayedPercentage": 16.8, "LastPlayedDate": "2026-10-01T20:00:00.0000000Z"
        },
        "MediaSources": [{
            "Id": "src", "Container": "mkv", "Size": 48_000_000_000_i64, "Bitrate": 60_000_000,
            "MediaStreams": [
                { "Type": "Video", "Codec": "hevc", "Width": 3840, "Height": 1600, "VideoRangeType": "DOVIWithHDR10",
                  "DvProfile": 8, "Index": 0, "IsDefault": true, "RealFrameRate": 23.976_025 },
                { "Type": "Audio", "Codec": "truehd", "Profile": "Dolby TrueHD + Dolby Atmos", "Channels": 8,
                  "Index": 1, "IsDefault": false }
            ]
        }]
    })
}

#[test]
fn a_jellyfin_item_is_read_and_given_back_in_the_same_shape() {
    let source = movie();
    let item: MediaItem = serde_json::from_value(source.clone()).unwrap();
    assert_eq!(item.id, "f0a1");
    assert_eq!(item.r#type, "Movie");
    assert_eq!(item.provider_id("Tmdb"), Some("603"));
    let data = item.user_data.as_ref().unwrap();
    assert_eq!(data.is_favorite, Some(true));
    // `Likes: null` vaut absent, comme `data?.Likes === true` le lisait.
    assert_eq!(data.likes, None);
    let video = &item.media_sources.as_ref().unwrap()[0].media_streams.as_ref().unwrap()[0];
    assert_eq!(
        video.video_range_type.as_ref().and_then(TextOrNumber::as_text),
        Some("DOVIWithHDR10")
    );

    let mut expected = source;
    // Ce que le modèle ne connaît pas n'est pas rendu ; `null` non plus.
    expected.as_object_mut().unwrap().remove("ServerId");
    expected["UserData"].as_object_mut().unwrap().remove("Likes");
    assert_eq!(serde_json::to_value(&item).unwrap(), expected);
}

#[test]
fn an_unreadable_field_is_none_and_the_item_survives() {
    let item: MediaItem = serde_json::from_value(json!({
        "Id": "x", "Name": 12, "ProductionYear": "deux mille", "Genres": "Drame",
        "UserData": { "Played": "oui", "IsFavorite": true },
        "MediaStreams": [{ "Type": "Video", "VideoRangeType": 3 }]
    }))
    .unwrap();
    assert_eq!(item.id, "x");
    assert_eq!(item.name, "");
    assert_eq!(item.production_year, None);
    assert_eq!(item.genres, None);
    let data = item.user_data.unwrap();
    assert_eq!((data.played, data.is_favorite), (None, Some(true)));
    let range = item.media_streams.unwrap()[0].video_range_type.clone();
    assert_eq!(range, Some(TextOrNumber::Number(3.0)));
}

#[test]
fn a_grouped_latest_additions_card_keeps_its_nulls() {
    let item: MediaItem = serde_json::from_value(json!({
        "Id": "s", "Name": "Série", "Type": "Series", "RecentlyAddedCount": 3,
        "LatestAdditions": {
            "EpisodeCount": 3, "SeasonNumbers": [2], "NewSeasonNumbers": [], "NewSeries": false,
            "LatestDate": null, "LatestSeasonId": "s2", "LatestSeasonNumber": 2
        }
    }))
    .unwrap();
    let back = serde_json::to_value(&item).unwrap();
    assert_eq!(back["LatestAdditions"]["LatestDate"], Value::Null);
    assert_eq!(back["LatestAdditions"]["LatestSeasonNumber"], 2);
}

#[test]
fn a_library_view_is_read() {
    let view: LibraryView =
        serde_json::from_value(json!({ "Id": "v", "Name": "Films", "CollectionType": "movies" })).unwrap();
    assert_eq!(view.collection_type.as_deref(), Some("movies"));
}
