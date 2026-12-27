//! Le modèle de la fiche et ses rangées, PAR LA PORTE : faits, images (par
//! la route de la session, sans jeton), distribution, données du compte.

use serde_json::{Value, json};

use crate::host::testing::{TestHost, json_response, path_and_query};

fn movie() -> Value {
    json!({
        "Id": "m1", "Name": "Matrix", "OriginalTitle": "The Matrix", "Type": "Movie", "ProductionYear": 1999,
        "RunTimeTicks": 81_600_000_000_i64, "OfficialRating": "R", "CommunityRating": 8.2,
        "Genres": ["Action", "SF"], "Studios": [{ "Name": "Warner" }], "Taglines": ["Libérez votre esprit"],
        "Overview": "Neo…", "ProviderIds": { "Tmdb": "603" },
        "ImageTags": { "Primary": "p1", "Logo": "l1" }, "BackdropImageTags": ["b1"],
        "People": [
            { "Id": "k1", "Name": "Keanu Reeves", "Role": "Neo", "Type": "Actor", "PrimaryImageTag": "kt" },
            { "Id": "w1", "Name": "Lana Wachowski", "Type": "Director" }
        ],
        "UserData": { "Played": false, "IsFavorite": true, "Likes": true, "PlayedPercentage": 25.0,
                      "PlaybackPositionTicks": 37_230_000_000_i64, "PlayCount": 0 }
    })
}

#[test]
fn the_fiche_view_reads_facts_images_people_and_the_account_data() {
    let host = TestHost::with_direct_session();
    host.http.handle(|request| {
        let path = path_and_query(&request.url).to_owned();
        path.contains("/Items/m1")
            .then(|| Ok(json_response(200, &movie().to_string())))
    });
    let reply = host.ask(json!({ "domain": "library", "type": "ficheView", "itemId": "m1" }));
    assert_eq!(reply["status"], "ok", "{reply}");
    let view = &reply["data"];
    assert_eq!(
        (view["name"].as_str(), view["originalTitle"].as_str()),
        (Some("Matrix"), Some("The Matrix"))
    );
    assert_eq!(
        (view["year"].as_f64(), view["runtimeMinutes"].as_f64()),
        (Some(1999.0), Some(136.0))
    );
    assert_eq!(view["studios"], json!(["Warner"]));
    assert_eq!(view["tagline"], "Libérez votre esprit");
    let backdrop = view["backdropUrl"].as_str().unwrap();
    assert!(
        backdrop.ends_with("/Items/m1/Images/Backdrop?maxWidth=1920&quality=90&tag=b1"),
        "{backdrop}"
    );
    assert!(
        !backdrop.contains("api_key") && !backdrop.contains("token"),
        "jamais de jeton dans une adresse"
    );
    // La lueur de raccord : le MÊME décor, réduit (`HeroAmbilight` : 128 de large, qualité 70).
    let halo = view["haloUrl"].as_str().unwrap();
    assert!(
        halo.ends_with("/Items/m1/Images/Backdrop?maxWidth=128&quality=70&tag=b1"),
        "{halo}"
    );
    assert!(view["logoUrl"].as_str().unwrap().contains("/Items/m1/Images/Logo"));
    assert_eq!(view["people"][0]["role"], "Neo");
    // Le générique : l'équipe d'abord, puis la distribution, avec ses initiales.
    assert_eq!(view["cast"]["crew"][0]["name"], "Lana Wachowski");
    assert_eq!(view["cast"]["crew"][0]["crewRoles"], json!(["Director"]));
    assert_eq!(view["cast"]["crew"][0]["initials"], "LW");
    assert_eq!(view["cast"]["actors"][0]["character"], "Neo");
    assert!(
        view["people"][0]["imageUrl"]
            .as_str()
            .unwrap()
            .contains("/Items/k1/Images/Primary")
    );
    assert_eq!(
        view["people"][1]["imageUrl"],
        Value::Null,
        "sans étiquette, pas de photo"
    );
    assert_eq!(view["userData"]["favorite"], true);
    assert_eq!(view["userData"]["watchlist"], true);
    assert_eq!(view["userData"]["resumeAt"], "1:02:03");
    // La reprise (`resumeState`) : il reste 74 minutes (arrondi au-dessus).
    assert_eq!(view["resume"]["remainingMinutes"], 74.0);
    assert_eq!(view["tmdbId"], "603");
}

#[test]
fn a_row_of_episodes_is_drawn_in_wide_cards_with_their_code() {
    let host = TestHost::with_direct_session();
    host.http.handle(|request| {
        let path = path_and_query(&request.url).to_owned();
        path.starts_with("/Shows/s1/Episodes").then(|| {
            let page = json!({ "Items": [{ "Id": "e1", "Name": "Pilote", "Type": "Episode", "ParentIndexNumber": 1,
                "IndexNumber": 2, "ImageTags": { "Primary": "et" }, "UserData": { "Played": true, "PlayCount": 1,
                "IsFavorite": false, "PlaybackPositionTicks": 0 } }] });
            Ok(json_response(200, &page.to_string()))
        })
    });
    let reply = host.ask(json!({ "domain": "library", "type": "ficheRow",
        "row": { "kind": "episodes", "seriesId": "s1", "seasonId": "sa1" } }));
    assert_eq!(reply["status"], "ok", "{reply}");
    let card = &reply["data"][0];
    assert_eq!(
        (
            card["episodeCode"].as_str(),
            card["wide"].as_bool(),
            card["watched"].as_bool()
        ),
        (Some("S01E02"), Some(true), Some(true))
    );
    assert!(
        card["imageUrl"]
            .as_str()
            .unwrap()
            .contains("/Items/e1/Images/Primary?maxWidth=640")
    );
}

#[test]
fn a_started_episode_shows_where_it_stopped_and_the_others_do_not() {
    let host = TestHost::with_direct_session();
    host.http.handle(|request| {
        let path = path_and_query(&request.url).to_owned();
        path.starts_with("/Shows/s1/Episodes").then(|| {
            let episode = |id: &str, at: i64| {
                json!({ "Id": id, "Name": id, "Type": "Episode", "MediaSources": [{ "Id": "m" }],
                    "Trickplay": { "m": { "320": { "Width": 320, "Height": 180, "TileWidth": 10, "TileHeight": 10,
                        "ThumbnailCount": 300, "Interval": 10000, "Bandwidth": 0 } } },
                    "UserData": { "Played": false, "PlaybackPositionTicks": at } })
            };
            // Arrêté à 1 125 s : la treizième case de la deuxième planche.
            let page = json!({ "Items": [episode("e1", 11_250_000_000), episode("e2", 0)] });
            Ok(json_response(200, &page.to_string()))
        })
    });
    let reply = host.ask(json!({ "domain": "library", "type": "ficheRow",
        "row": { "kind": "episodes", "seriesId": "s1", "seasonId": "sa1" } }));
    let frame = &reply["data"][0]["resumeFrame"];
    assert!(
        frame["url"]
            .as_str()
            .unwrap_or_else(|| panic!("pas d'instant : {reply}"))
            .contains("/Videos/e1/Trickplay/320/1.jpg")
    );
    assert_eq!((frame["col"].as_f64(), frame["row"].as_f64()), (Some(2.0), Some(1.0)));
    assert!(reply["data"][1].get("resumeFrame").is_none());
}

#[test]
fn a_season_card_says_how_many_episodes_it_holds() {
    let host = TestHost::with_direct_session();
    host.http.handle(|request| {
        let path = path_and_query(&request.url).to_owned();
        if path.starts_with("/Shows/s1/Seasons") {
            let page = json!({ "Items": [
                { "Id": "sa1", "Name": "Saison 1", "Type": "Season", "IndexNumber": 1, "ChildCount": 7 },
                { "Id": "sa2", "Name": "Saison 2", "Type": "Season", "IndexNumber": 2, "RecursiveItemCount": 13, "ChildCount": 9 },
                { "Id": "sa0", "Name": "Spéciaux", "Type": "Season", "IndexNumber": 0 }
            ] });
            return Some(Ok(json_response(200, &page.to_string())));
        }
        path.starts_with("/Shows/s1/").then(|| Ok(json_response(200, r#"{"Items":[]}"#)))
    });
    let reply = host.ask(json!({ "domain": "library", "type": "ficheRow",
        "row": { "kind": "seasons", "seriesId": "s1" } }));
    assert_eq!(reply["status"], "ok", "{reply}");
    let counts: Vec<Value> = reply["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|card| card["episodeCount"].clone())
        .collect();
    assert_eq!(counts, [json!(7.0), json!(13.0), Value::Null]);
}

/// REC-34 : la fiche d'un ÉPISODE montre aussi les bonus de sa saison (« Retour sur la saison »).
#[test]
fn an_episode_card_row_brings_the_extras_of_its_season() {
    let host = TestHost::with_direct_session();
    host.http.handle(|request| {
        let path = path_and_query(&request.url).to_owned();
        let body = if path.contains("/Items/e1/SpecialFeatures") {
            json!([{ "Id": "x-ep", "Name": "Coulisses", "Type": "Video", "ExtraType": "BehindTheScenes" }])
        } else if path.contains("/Items/sa1/SpecialFeatures") {
            json!([{ "Id": "x-season", "Name": "Retour sur la saison", "Type": "Video", "ExtraType": "Featurette" }])
        } else if path.contains("/LocalTrailers") || path.contains("/SpecialFeatures") {
            json!([])
        } else if path.starts_with("/Shows/s1/Seasons") {
            json!({ "Items": [
                { "Id": "sa1", "Name": "Saison 1", "Type": "Season", "IndexNumber": 1, "SpecialFeatureCount": 1, "LocalTrailerCount": 0 },
                { "Id": "sa2", "Name": "Saison 2", "Type": "Season", "IndexNumber": 2, "SpecialFeatureCount": 0, "LocalTrailerCount": 0 }
            ] })
        } else if path.contains("/Items/e1") {
            json!({ "Id": "e1", "Name": "Pilote", "Type": "Episode", "SeriesId": "s1", "ParentIndexNumber": 1,
                    "SpecialFeatureCount": 1, "LocalTrailerCount": 0 })
        } else {
            return None;
        };
        Some(Ok(json_response(200, &body.to_string())))
    });
    let reply = host.ask(json!({ "domain": "library", "type": "ficheRow",
        "row": { "kind": "itemExtras", "itemId": "e1" } }));
    assert_eq!(reply["status"], "ok", "{reply}");
    let ids: Vec<&str> = reply["data"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|card| card["id"].as_str())
        .collect();
    assert_eq!(
        ids,
        ["x-ep", "x-season"],
        "l'épisode d'abord, puis sa saison ; la saison 2 n'a rien"
    );
}

#[test]
fn a_title_opened_is_asked_once_for_its_page_its_gestures_and_its_reel() {
    let host = TestHost::with_direct_session();
    let film = json!({ "Id": "f1", "Name": "Un film", "Type": "Movie", "RunTimeTicks": 600_000_000_i64, "CanDelete": false,
        "UserData": { "Played": false, "PlaybackPositionTicks": 0, "PlayCount": 0, "IsFavorite": false, "Key": "f1" } });
    // Jellyfin met un peu de temps : les deux demandes du même toucher se croisent.
    host.http.latency(&host.time, 40);
    host.http
        .handle(move |request| (request.url.contains("/Items/f1")).then(|| Ok(json_response(200, &film.to_string()))));
    let core = host.core();
    let ask = |kind: &str| json!({ "domain": "library", "type": kind, "itemId": "f1" }).to_string();
    let (page, sheet) = (ask("ficheView"), ask("titleSheet"));
    let beside = core.clone();
    let gestures: std::rc::Rc<std::cell::RefCell<String>> = std::rc::Rc::default();
    let told = gestures.clone();
    // Rangée sur le tas : sans optimisation, deux questions entières ne tiennent pas dans la pile d'un essai.
    let _ = host.spawn(async move {
        let answer = Box::pin(beside.dispatch(&sheet)).await;
        *told.borrow_mut() = answer;
    });
    let opened = host.block_on(core.dispatch(&page));
    host.advance(1_000);
    assert!(
        opened.contains("\"ok\"") && gestures.borrow().contains("\"ok\""),
        "{opened} {gestures:?}"
    );
    host.ask(json!({ "domain": "library", "type": "titleReel", "itemId": "f1" }));
    let whole = |urls: Vec<String>| urls.iter().filter(|url| url.contains("/Items/f1?")).count();
    assert_eq!(whole(host.http.urls()), 1, "{:?}", host.http.urls());
    // Plus tard, le film en couleurs relit : ce qu'on gardait a vieilli.
    host.advance(61_000);
    host.ask(json!({ "domain": "library", "type": "titleReel", "itemId": "f1" }));
    assert_eq!(whole(host.http.urls()), 2);
}
