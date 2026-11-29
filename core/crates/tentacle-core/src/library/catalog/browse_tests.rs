//! La grille d'une bibliothèque : l'état dans l'adresse, les gestes, la
//! requête du catalogue — ce que faisaient `useLibraryFilters` et `LibraryGrid`.

use serde_json::json;

use super::browse::{
    BrowseGesture as G, BrowseState, active_count, apply, catalog_filters, parse_query, serialize_query, years_between,
};
use super::search_params::SearchParams;
use crate::host::testing::TestHost;

#[test]
fn a_bare_address_is_the_default_and_only_departures_are_written() {
    assert_eq!(parse_query(""), BrowseState::default());
    assert_eq!(serialize_query(&BrowseState::default(), ""), "");
    let state = parse_query(
        "?q=la+nuit&genres=g1,g2&from=1990&to=1999&rating=7.5&status=IsUnplayed&fav=1&order=desc&sort=DateCreated",
    );
    assert_eq!(state.search, "la nuit");
    assert_eq!(state.genre_ids, ["g1", "g2"]);
    assert_eq!((state.year_from, state.year_to), (Some(1990), Some(1999)));
    assert_eq!(state.rating_min, Some(7.5));
    assert!(state.is_favorite);
    assert_eq!(
        (state.sort_by.as_str(), state.sort_order.as_str()),
        ("DateCreated", "Descending")
    );
    assert_eq!(
        active_count(&state),
        5,
        "genres, années, note, statut, favoris — pas la recherche"
    );
    // Les autres paramètres de l'adresse sont gardés ; l'écriture est celle d'un formulaire.
    let written = serialize_query(&state, "?vue=grille");
    assert_eq!(
        written,
        "vue=grille&q=la+nuit&genres=g1%2Cg2&from=1990&to=1999&rating=7.5&status=IsUnplayed&fav=1&sort=DateCreated&order=desc"
    );
    assert_eq!(parse_query(&written), state, "aller-retour");
}

#[test]
fn unreadable_numbers_are_dropped_and_a_rating_writes_like_javascript() {
    let state = parse_query("from=abc&to=&rating=8&platforms=8,x,337");
    assert_eq!((state.year_from, state.year_to), (None, None));
    assert_eq!(state.platform_ids, [8, 337]);
    assert_eq!(serialize_query(&state, ""), "platforms=8%2C337&rating=8");
}

#[test]
fn gestures_toggle_set_clear_and_reset_keeps_the_search() {
    let mut state = BrowseState::default();
    for gesture in [
        G::SetSearch { value: "dune".into() },
        G::ToggleGenre { id: "g1".into() },
        G::ToggleGenre { id: "g2".into() },
        G::ToggleGenre { id: "g1".into() },
        G::SetYearFrom { value: Some(2000) },
        G::SetRatingMin { value: Some(6.0) },
    ] {
        state = apply(&state, gesture);
    }
    assert_eq!(state.genre_ids, ["g2"]);
    assert_eq!(active_count(&state), 3);
    let cleared = apply(&apply(&state, G::ClearYears), G::ClearRating);
    assert_eq!(active_count(&cleared), 1);
    // Une pastille de statut retire les favoris ; les favoris posés retirent le statut.
    let favorite = apply(
        &apply(
            &state,
            G::PickStatus {
                value: Some("IsUnplayed".into()),
            },
        ),
        G::ToggleFavorite,
    );
    assert!(favorite.is_favorite && favorite.status_filter.is_none());
    let status = apply(
        &favorite,
        G::PickStatus {
            value: Some("IsResumable".into()),
        },
    );
    assert!(!status.is_favorite && status.status_filter.as_deref() == Some("IsResumable"));
    let reset = apply(&state, G::Reset);
    assert_eq!(reset.search, "dune", "« Réinitialiser » ne touche pas la recherche");
    assert_eq!(active_count(&reset), 0);
}

#[test]
fn the_catalog_request_follows_the_grid() {
    assert_eq!(years_between(None, None, 2026), None);
    assert_eq!(years_between(Some(2024), None, 2026).unwrap(), ["2024", "2025", "2026"]);
    assert_eq!(years_between(None, Some(1901), 2026).unwrap(), ["1900", "1901"]);
    let mut state = parse_query("genres=g1&platforms=8");
    state.search = "x".into();
    let filters = catalog_filters(&state, Some(vec!["fre".into(), "fra".into()]), None, 2026);
    let filters = serde_json::to_value(&filters).unwrap();
    assert_eq!(
        filters,
        json!({ "sortBy": "SortName", "sortOrder": "Ascending", "genreIds": ["g1"], "searchTerm": "x",
            "limit": 500, "audioLanguages": ["fre", "fra"] })
    );
}

#[test]
fn the_door_parses_applies_and_views() {
    let host = TestHost::new();
    let parsed = host.ask(json!({ "domain": "library", "type": "browseParse", "query": "?genres=g1" }));
    let state = parsed["data"].clone();
    assert_eq!(state["genreIds"], json!(["g1"]));
    let applied = host.ask(json!({ "domain": "library", "type": "browseApply", "state": state,
        "gesture": { "kind": "setIsFavorite", "value": true }, "base": "?genres=g1" }));
    assert_eq!(applied["data"]["query"], "genres=g1&fav=1");
    let view = host.ask(json!({ "domain": "library", "type": "browseView", "state": applied["data"]["state"] }));
    assert_eq!(view["data"]["activeCount"], 2);
    assert_eq!(view["data"]["catalog"]["isFavorite"], true);
    assert_eq!(view["data"]["catalog"]["limit"], 50);
}

#[test]
fn search_params_set_replace_the_first_and_drop_the_others() {
    let mut params = SearchParams::parse("a=1&b=2&a=3");
    params.set("a", "x y".into());
    assert_eq!(params.to_string(), "a=x+y&b=2");
    params.delete("b");
    params.set("c", "é/&".into());
    assert_eq!(params.to_string(), "a=x+y&c=%C3%A9%2F%26");
    assert_eq!(SearchParams::parse("c=%C3%A9%2F%26").get("c"), Some("é/&"));
}

#[test]
fn library_languages_group_jellyfin_codes_under_one_language() {
    use crate::library::remote::languages::{language_values, parse_library_languages};
    assert_eq!(
        parse_library_languages(&json!({ "Genres": [] })),
        None,
        "Jellyfin d'avant 12 : pas de filtre"
    );
    let parsed = parse_library_languages(&json!({
        "AudioLanguages": [{ "Name": "French", "Value": "fre" }, { "Name": "Français", "Value": " fra " }, { "Value": "jpn" }, { "Value": "" }],
    }))
    .unwrap();
    assert_eq!(parsed.audio.len(), 2);
    assert_eq!(parsed.audio[0].code, "fr");
    assert_eq!(language_values(&parsed.audio, Some("fr")).unwrap(), ["fre", "fra"]);
    assert_eq!(language_values(&parsed.audio, None), None);
    assert!(parsed.subtitle.is_empty());
}

#[test]
fn a_page_of_the_grid_comes_as_cards_from_the_state_of_its_bar() {
    use crate::host::testing::{TEST_USER_ID, json_response, path_and_query};
    assert_eq!(super::browse_door::year_of(0), 1970);
    assert_eq!(super::browse_door::year_of(1_794_600_000_000), 2026, "13/11/2026");
    let host = TestHost::with_direct_session();
    host.http.handle(|request| {
        let url = path_and_query(&request.url);
        url.starts_with(&format!("/Users/{TEST_USER_ID}/Items?ParentId=lib"))
            .then(|| {
                let page = json!({ "TotalRecordCount": 3, "Items": [{ "Id": "m", "Name": "Film", "Type": "Movie",
                "ImageTags": { "Primary": "p" } }] });
                Ok(json_response(200, &page.to_string()))
            })
    });
    let state = serde_json::to_value(parse_query("status=IsUnplayed")).unwrap();
    let reply = host.ask(
        json!({ "domain": "library", "type": "browseCards", "libraryId": "lib", "state": state,
        "imageSizes": { "posterHeight": 450, "bannerHeight": 400, "logoHeight": 120 } }),
    );
    let page = &reply["data"];
    assert_eq!(page["total"], 3, "{reply}");
    assert_eq!(page["nextPageStart"], 1);
    assert_eq!(
        page["cards"][0]["posterUrl"],
        "https://jellyfin.test/Items/m/Images/Primary?maxHeight=450&tag=p"
    );
    let url = host.http.last().unwrap().url;
    assert!(url.contains("&Filters=IsUnplayed") && url.contains("Limit=50"), "{url}");
}
