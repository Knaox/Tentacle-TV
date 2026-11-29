//! Les bibliothèques lues chez Jellyfin, PAR LA PORTE, dans les deux modes —
//! sur un réseau de doublure.

use serde_json::{Value, json};

use super::tests::{ask, ok, param, params, path_of};
use crate::host::HttpMethod;
use crate::host::testing::{TEST_USER_ID, TestHost, json_response};

pub(super) fn both_modes() -> [(TestHost, &'static str); 2] {
    [
        (TestHost::with_direct_session(), "https://jellyfin.test"),
        (TestHost::with_server_session(), "https://tentacle.test/api/jellyfin"),
    ]
}

/// Les requêtes faites à Jellyfin (sans celles du socle au serveur Tentacle).
pub(super) fn jellyfin_urls(host: &TestHost, base: &str) -> Vec<String> {
    host.http
        .urls()
        .into_iter()
        .filter(|url| url.starts_with(base))
        .collect()
}

#[test]
fn libraries_come_with_their_real_count_and_random_titles() {
    for (host, base) in both_modes() {
        host.http.handle(|request| {
            let url = &request.url;
            let parent = param(url, "ParentId");
            match (
                path_of(url).ends_with("/Views"),
                parent.as_deref(),
                param(url, "SortBy").as_deref(),
            ) {
                (true, _, _) => ok(json!({ "Items": [
                    { "Id": "films", "Name": "Films", "CollectionType": "movies", "ChildCount": 3 },
                    { "Id": "series", "Name": "Séries", "CollectionType": "tvshows", "ChildCount": 9 }] })),
                (_, Some("films"), None) => ok(json!({ "Items": [], "TotalRecordCount": 412 })),
                (_, Some("films"), Some("Random")) => ok(json!({ "Items": [
                    { "Id": "f1", "BackdropImageTags": ["b"], "ImageTags": { "Primary": "p" } },
                    { "Id": "f2", "BackdropImageTags": [], "ImageTags": {} }] })),
                // La bibliothèque de séries ne répond ni à son compte ni à ses titres au hasard.
                (_, Some("series"), _) => Some(Ok(json_response(500, "{}"))),
                _ => None,
            }
        });
        let reply = ask(&host, json!({ "type": "libraries" }));
        assert_eq!(
            reply["data"],
            json!([
                { "Id": "films", "Name": "Films", "CollectionType": "movies", "ChildCount": 3, "RecursiveItemCount": 412,
                  "_randomItems": [{ "id": "f1", "hasBackdrop": true, "hasPrimary": true }, { "id": "f2", "hasBackdrop": false, "hasPrimary": false }] },
                { "Id": "series", "Name": "Séries", "CollectionType": "tvshows", "ChildCount": 9, "RecursiveItemCount": 9, "_randomItems": [] },
            ]),
            "{reply}"
        );
        let urls = jellyfin_urls(&host, base);
        assert_eq!(urls[0], format!("{base}/Users/{TEST_USER_ID}/Views"));
        let count = urls
            .iter()
            .find(|url| param(url, "Limit").as_deref() == Some("0"))
            .unwrap();
        assert_eq!(param(count, "IncludeItemTypes").as_deref(), Some("Movie,Series"));
        assert_eq!(param(count, "EnableTotalRecordCount").as_deref(), Some("true"));
        assert_eq!(param(count, "IsMissing").as_deref(), Some("false"));
    }
}

#[test]
fn a_catalog_page_is_asked_with_the_path_of_today() {
    for (host, base) in both_modes() {
        host.http.handle(|request| {
            path_of(&request.url).ends_with("/Items").then(|| {
                Ok(json_response(
                    200,
                    &json!({ "TotalRecordCount": 137, "Items": [
                    { "Id": "m", "Name": "Film", "Type": "Movie" },
                    { "Id": "s", "Name": "Série vide", "Type": "Series", "RecursiveItemCount": 0 }] })
                    .to_string(),
                ))
            })
        });
        let reply = ask(
            &host,
            json!({ "type": "libraryPage", "libraryId": "lib-1",
            "filters": { "sortBy": "SortName", "sortOrder": "Ascending", "genreIds": ["g1"], "fields": "grid" }, "pageStart": 30 }),
        );
        assert_eq!(
            reply["data"],
            // La page dit où commence la suivante : après ce que Jellyfin a rendu.
            json!({ "Items": [{ "Id": "m", "Name": "Film", "Type": "Movie" }], "TotalRecordCount": 137, "_serverCount": 2,
                "_nextPageStart": 32 })
        );
        let url = jellyfin_urls(&host, base).pop().unwrap();
        assert_eq!(
            url,
            format!(
                "{base}/Users/{TEST_USER_ID}/Items?ParentId=lib-1&SortBy=SortName&SortOrder=Ascending&IncludeItemTypes=Movie,Series\
                &Recursive=true&Fields=RecursiveItemCount&ExcludeLocationTypes=Virtual&IsMissing=false&EnableImageTypes=Primary,Backdrop\
                &ImageTypeLimit=1&Limit=30&StartIndex=30&EnableTotalRecordCount=true&EnableUserData=true&GenreIds=g1"
            )
        );
    }
}

/// Un Jellyfin qui compte les titres par genre.
fn counting_genres(host: &TestHost, missing: Option<&'static str>) {
    host.http.handle(move |request| {
        let url = &request.url;
        if !path_of(url).ends_with("/Items") || param(url, "Limit").as_deref() != Some("1") {
            return None;
        }
        let genre = param(url, "GenreIds")?;
        if Some(genre.as_str()) == missing {
            return Some(Ok(json_response(500, "{}")));
        }
        let total = match genre.as_str() {
            "g-action" => 12,
            "g-drame" => 40,
            "g-doc" => 2,
            "g-west" => 1,
            _ => 0,
        };
        ok(json!({ "Items": [], "TotalRecordCount": total }))
    });
}

fn group_rows_intent() -> Value {
    json!({ "type": "libraryGroupRows", "libraryId": "lib-1", "mode": "genre",
        "base": { "statusFilter": "IsUnplayed", "fields": "light" },
        "context": { "genres": [{ "id": "g-action", "name": "Action" }, { "id": "g-drame", "name": "Drame" },
            { "id": "g-doc", "name": "Documentaire" }, { "id": "g-west", "name": "Western" }, { "id": "g-vide", "name": "Vide" }],
            "currentYear": 2026, "genreIds": [], "yearFrom": null, "yearTo": null, "ratingMin": null } })
}

#[test]
fn a_library_is_laid_out_in_rows_once_every_count_is_known() {
    let host = TestHost::with_direct_session();
    counting_genres(&host, None);
    let reply = ask(&host, group_rows_intent());
    let rows = reply["data"].as_array().unwrap();
    let keys: Vec<&str> = rows.iter().filter_map(|row| row["key"].as_str()).collect();
    assert_eq!(keys, ["genre:g-drame", "genre:g-action", "genre:other"]);
    assert_eq!(rows[0]["count"], 40);
    // Les filtres de la rangée : ceux de la bibliothèque, le groupe, sa page.
    assert_eq!(
        rows[0]["filters"],
        json!({ "statusFilter": "IsUnplayed", "fields": "light", "genreIds": ["g-drame"], "limit": 24 })
    );
    assert_eq!(rows[2]["filters"]["genreIds"], json!(["g-doc", "g-west"]));
    let count = host
        .http
        .urls()
        .into_iter()
        .find(|url| param(url, "GenreIds").as_deref() == Some("g-drame"))
        .unwrap();
    assert_eq!(param(&count, "Filters").as_deref(), Some("IsUnplayed"));
    assert_eq!(param(&count, "EnableImages").as_deref(), Some("false"));

    // Un compte qui ne répond pas : pas de rangées (leur ordre en dépend).
    let partial = TestHost::with_direct_session();
    counting_genres(&partial, Some("g-doc"));
    assert_eq!(ask(&partial, group_rows_intent())["data"], Value::Null);
    let counts = ask(
        &partial,
        json!({ "type": "libraryCounts", "libraryId": "lib-1",
        "filters": [{ "genreIds": ["g-drame"] }, { "genreIds": ["g-doc"] }] }),
    );
    assert_eq!(counts["data"], json!([40, null]));
}

#[test]
fn a_rating_group_row_reads_its_slice_of_the_rated_list() {
    let host = TestHost::with_direct_session();
    host.http.handle(|request| {
        let url = &request.url;
        let floor = param(url, "MinCommunityRating")?;
        let total = match floor.as_str() {
            "8" => 10,
            "7" => 25,
            "6" => 31,
            _ => 60,
        };
        ok(json!({ "Items": [], "TotalRecordCount": total }))
    });
    let mut intent = group_rows_intent();
    intent["mode"] = json!("rating");
    intent["base"] = json!({});
    let reply = ask(&host, intent);
    let rows = reply["data"].as_array().unwrap();
    assert_eq!(rows.len(), 4);
    assert_eq!(rows[1]["slice"], json!({ "offset": 10, "limit": 15 }));
    assert_eq!(
        rows[1]["filters"],
        json!({ "sortBy": "CommunityRating,SortName", "sortOrder": "Descending", "limit": 24, "minCommunityRating": 7.0, "offset": 10, "maxItems": 15 })
    );
}

#[test]
fn genres_and_studios_are_read_for_the_account() {
    let host = TestHost::with_direct_session();
    host.http.json(
        HttpMethod::Get,
        "/Genres",
        200,
        r#"{"Items":[{"Id":"g1","Name":"Drame","Type":"Genre"}]}"#,
    );
    host.http.json(
        HttpMethod::Get,
        "/Studios",
        200,
        r#"{"Items":[{"Id":"s1","Name":"Ghibli"}]}"#,
    );
    assert_eq!(
        ask(&host, json!({ "type": "libraryGenres", "libraryId": "lib" }))["data"],
        json!([{ "Id": "g1", "Name": "Drame" }])
    );
    assert_eq!(
        params(&host.http.last().unwrap().url),
        [
            ("ParentId", "lib"),
            ("UserId", TEST_USER_ID),
            ("Fields", "PrimaryImageAspectRatio")
        ]
        .map(|(k, v)| (k.to_owned(), v.to_owned()))
    );
    assert_eq!(
        ask(&host, json!({ "type": "libraryStudios", "libraryId": "lib" }))["data"],
        json!([{ "Id": "s1", "Name": "Ghibli" }])
    );
}
