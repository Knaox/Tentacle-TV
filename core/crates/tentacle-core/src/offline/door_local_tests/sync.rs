//! La file des rapports hors ligne et son DRAIN, par la porte, dans les deux
//! modes : un rapport reste en file tant que le réseau se tait, part au drain
//! (méthode, chemin, corps relevés), et n'est marqué que quand le serveur l'a
//! pris. Le serveur plus récent l'emporte.

use serde_json::{Value, json};

use super::kit::{Bench, kept, save, source, types};
use crate::host::testing::{TEST_TOKEN, TEST_USER_ID, path_and_query};
use crate::host::{HttpMethod, HttpRequest};
use crate::offline::rules::js_date::js_date_to_iso_string;

/// Les deux modes : par le proxy du serveur Tentacle, et Jellyfin en direct.
pub fn modes() -> [(Bench, &'static str); 2] {
    [(Bench::server(), "/api/jellyfin"), (Bench::direct(), "")]
}

pub fn sync(bench: &Bench, scope: &str) -> Value {
    bench.ask("syncPlaybackState", json!({ "scope": scope }))
}

fn pending(bench: &Bench) -> Value {
    bench.ask("pendingReports", json!({}))
}

/// Les requêtes vers Jellyfin depuis le dernier relevé : méthode, chemin, corps.
pub struct Calls {
    seen: usize,
}

impl Calls {
    pub fn start(bench: &Bench) -> Self {
        Self {
            seen: bench.host.http.requests().len(),
        }
    }

    pub fn take(&mut self, bench: &Bench) -> Vec<HttpRequest> {
        let all = bench.host.http.requests();
        let fresh = all[self.seen..].to_vec();
        self.seen = all.len();
        fresh
    }
}

pub fn told(requests: &[HttpRequest]) -> Vec<(HttpMethod, String)> {
    requests
        .iter()
        .map(|request| (request.method, path_and_query(&request.url).to_owned()))
        .collect()
}

fn body(request: &HttpRequest) -> Value {
    serde_json::from_slice(request.body.as_deref().expect("un corps")).expect("du JSON")
}

/// L'état serveur d'un titre que personne n'a vu ailleurs.
pub fn unseen(prefix: &str, bench: &Bench, ids: &[&str]) {
    let items: Vec<Value> = ids
        .iter()
        .map(|id| json!({ "Id": id, "UserData": { "Played": false, "PlaybackPositionTicks": 0 } }))
        .collect();
    let path = format!("{prefix}/Users/{TEST_USER_ID}/Items");
    bench
        .host
        .http
        .json(HttpMethod::Get, &path, 200, &json!({ "Items": items }).to_string());
}

#[test]
fn a_report_stays_queued_while_the_network_is_silent_then_leaves_at_the_drain() {
    for (bench, prefix) in modes() {
        bench.open(json!({}));
        kept(&bench, "film", b"film");
        let watched_at = bench.host.now_ms();
        save(&bench, "film", 6_000_000_000, false);
        let queued = pending(&bench);
        assert_eq!(queued.as_array().map(Vec::len), Some(1));
        assert_eq!(
            (&queued[0]["itemId"], &queued[0]["positionTicks"], &queued[0]["played"]),
            (&json!("film"), &json!(6_000_000_000_i64), &json!(false))
        );
        assert_eq!(queued[0]["occurredAtUtc"], watched_at);
        bench.events();

        // Le réseau se tait : rien ne casse, rien n'est marqué — le rapport attend.
        assert_eq!(sync(&bench, "pending"), json!({ "pushed": 0, "pulled": 0 }));
        assert_eq!(pending(&bench), queued);
        assert!(bench.events().is_empty());

        // Le réseau revient : l'état serveur est lu, puis le rapport part — position et date réelle.
        unseen(prefix, &bench, &["film"]);
        let report_path = format!("{prefix}/UserItems/film/UserData");
        bench.host.http.json(HttpMethod::Post, &report_path, 204, "");
        let mut calls = Calls::start(&bench);
        assert_eq!(sync(&bench, "pending"), json!({ "pushed": 1, "pulled": 0 }));
        let requests = calls.take(&bench);
        assert_eq!(
            told(&requests),
            [
                (
                    HttpMethod::Get,
                    format!("{prefix}/Users/{TEST_USER_ID}/Items?ids=film&enableUserData=true")
                ),
                (HttpMethod::Post, report_path.clone()),
            ]
        );
        let date = js_date_to_iso_string(watched_at as f64).expect("une date");
        assert_eq!(
            body(&requests[1]),
            json!({ "PlaybackPositionTicks": 6_000_000_000_i64, "LastPlayedDate": date })
        );
        // Jellyfin refuse « 6000000000.0 » pour un entier.
        let text = String::from_utf8_lossy(requests[1].body.as_deref().unwrap_or_default()).into_owned();
        assert!(text.contains("\"PlaybackPositionTicks\":6000000000,"), "{text}");
        // Au nom de l'utilisateur de la session ; le jeton en en-tête, jamais dans l'adresse.
        let carried = requests[1].headers.iter().any(|(_, value)| value.contains(TEST_TOKEN));
        assert!(carried && !requests[1].url.contains(TEST_TOKEN));
        assert_eq!(pending(&bench), json!([]));
        assert_eq!(types(&bench.events()), ["playbackChanged"]);

        // Plus rien en file : un tour de plus ne demande rien.
        assert_eq!(sync(&bench, "pending"), json!({ "pushed": 0, "pulled": 0 }));
        assert!(calls.take(&bench).is_empty());

        // Un titre VU passe par « marquer comme lu », avec la date du visionnage.
        bench.host.advance(60_000);
        let finished_at = bench.host.now_ms();
        save(&bench, "film", 0, true);
        // Le serveur en est resté au rapport d'avant : la position, à sa date.
        let known = json!({ "Items": [{ "Id": "film", "UserData": {
            "Played": false, "PlaybackPositionTicks": 6_000_000_000_i64, "LastPlayedDate": date,
        } }] });
        let items_path = format!("{prefix}/Users/{TEST_USER_ID}/Items");
        bench
            .host
            .http
            .json(HttpMethod::Get, &items_path, 200, &known.to_string());
        let date = js_date_to_iso_string(finished_at as f64).expect("une date");
        let played_path = format!("{prefix}/Users/{TEST_USER_ID}/PlayedItems/film");
        bench.host.http.json(HttpMethod::Post, &played_path, 200, "{}");
        calls.take(&bench);
        assert_eq!(sync(&bench, "pending"), json!({ "pushed": 1, "pulled": 0 }));
        let requests = calls.take(&bench);
        let expected = format!("{played_path}?datePlayed={}", date.replace(':', "%3A"));
        assert_eq!(told(&requests)[1], (HttpMethod::Post, expected));
        assert!(requests[1].body.is_none(), "« marquer comme lu » n'a pas de corps");
        assert_eq!(pending(&bench), json!([]));
        assert_eq!(source(&bench, "film")["played"], true);
    }
}

/// Un titre fini hors ligne que le serveur n'avait jamais vu (« non vu », sans date, position 0)
/// RESTE vu sur l'appareil après le tour qui vient de le dire « vu » au serveur : la lecture
/// groupée se fait AVANT l'envoi, et elle est périmée pour un titre que le serveur vient de prendre.
/// (Le TypeScript — `resync.ts` du mobile, `playbackSync.ts` du bureau d'avant — le dé-marquait ;
/// ce test tenait ce comportement et s'est retourné avec J-5 de la vague 4J : chaque « Marquer comme
/// vu » hors ligne y tombait.)
#[test]
fn a_title_finished_offline_and_unknown_to_the_server_stays_watched_after_the_round() {
    for (bench, prefix) in modes() {
        bench.open(json!({}));
        kept(&bench, "film", b"film");
        save(&bench, "film", 0, true);
        unseen(prefix, &bench, &["film"]);
        let played_path = format!("{prefix}/Users/{TEST_USER_ID}/PlayedItems/film");
        bench.host.http.json(HttpMethod::Post, &played_path, 200, "{}");
        let watched_at = bench.host.now_ms();
        assert_eq!(sync(&bench, "pending"), json!({ "pushed": 1, "pulled": 0 }));
        assert_eq!(bench.host.http.count(HttpMethod::Post, &played_path), 1);
        // Le serveur dit désormais ce qu'il a pris : vu, à la date du visionnage. Relu avant la
        // lecture (`localSource`), il ne change rien — et un appareil dé-marqué par le tour (l'ancien
        // comportement) ne se re-marquerait pas : sa ligne serait plus récente que cette date.
        let items = json!({ "Items": [{ "Id": "film", "UserData": {
            "Played": true, "PlaybackPositionTicks": 0,
            "LastPlayedDate": js_date_to_iso_string(watched_at as f64).expect("une date"),
        } }] });
        let path = format!("{prefix}/Users/{TEST_USER_ID}/Items");
        bench.host.http.json(HttpMethod::Get, &path, 200, &items.to_string());
        assert_eq!(source(&bench, "film")["played"], true);
    }
}

#[test]
fn the_server_wins_when_it_saw_the_title_after_the_report() {
    for (bench, prefix) in modes() {
        bench.open(json!({}));
        kept(&bench, "film", b"film");
        let watched_at = bench.host.now_ms();
        save(&bench, "film", 1_000, false);
        // Vu en entier ailleurs, une heure plus tard.
        let later = js_date_to_iso_string((watched_at + 3_600_000) as f64).expect("une date");
        let items = json!({ "Items": [{ "Id": "film", "UserData": {
            "Played": true, "PlaybackPositionTicks": 0, "LastPlayedDate": later,
        } }] });
        let path = format!("{prefix}/Users/{TEST_USER_ID}/Items");
        bench.host.http.json(HttpMethod::Get, &path, 200, &items.to_string());
        bench.events();
        let mut calls = Calls::start(&bench);
        // Dernier écrivain gagne : rien n'est poussé, l'état du serveur revient.
        assert_eq!(sync(&bench, "pending"), json!({ "pushed": 0, "pulled": 1 }));
        let requests = calls.take(&bench);
        assert!(
            requests.iter().all(|request| request.method == HttpMethod::Get),
            "aucun rapport ne part"
        );
        assert_eq!(pending(&bench), json!([]));
        let now = source(&bench, "film");
        assert_eq!((&now["played"], &now["positionTicks"]), (&json!(true), &json!(0)));
        assert_eq!(types(&bench.events()), ["playbackChanged"]);
    }
}

#[test]
fn a_failure_stops_the_drain_and_a_title_lost_for_the_server_is_passed() {
    for (bench, prefix) in modes() {
        bench.open(json!({}));
        for item in ["perdu", "film", "suite"] {
            kept(&bench, item, item.as_bytes());
            save(&bench, item, 1_000, false);
            bench.host.advance(1_000);
        }
        unseen(prefix, &bench, &["perdu", "film", "suite"]);
        let report = |item: &str| format!("{prefix}/UserItems/{item}/UserData");
        // Le serveur ne connaît plus le premier, prend le deuxième, tombe au troisième.
        bench.host.http.json(HttpMethod::Post, &report("perdu"), 404, "{}");
        bench.host.http.json(HttpMethod::Post, &report("film"), 204, "");
        bench.host.http.json(HttpMethod::Post, &report("suite"), 503, "{}");
        assert_eq!(sync(&bench, "pending"), json!({ "pushed": 1, "pulled": 0 }));
        // Seul ce que le serveur n'a pas pris reste en file, pour le prochain tour.
        let left = pending(&bench);
        assert_eq!(left.as_array().map(Vec::len), Some(1));
        assert_eq!(left[0]["itemId"], "suite");
        // Le serveur revenu, le reste part.
        bench.host.http.json(HttpMethod::Post, &report("suite"), 204, "");
        assert_eq!(sync(&bench, "pending"), json!({ "pushed": 1, "pulled": 0 }));
        assert_eq!(pending(&bench), json!([]));
    }
}

#[test]
fn only_the_latest_report_of_a_title_leaves_and_a_refused_token_stops_everything() {
    let (bench, prefix) = (Bench::server(), "/api/jellyfin");
    bench.open(json!({}));
    kept(&bench, "film", b"film");
    // Dix secondes de lecture, trois écritures : une seule ligne compte au drain.
    for position in [1_000, 2_000, 3_000] {
        save(&bench, "film", position, false);
        bench.host.advance(10_000);
    }
    assert_eq!(pending(&bench).as_array().map(Vec::len), Some(1));
    assert_eq!(pending(&bench)[0]["positionTicks"], 3_000);
    // Un jeton refusé arrête le tour — et ne déconnecte personne.
    let path = format!("{prefix}/Users/{TEST_USER_ID}/Items");
    bench.host.http.json(HttpMethod::Get, &path, 401, "{}");
    let report_path = format!("{prefix}/UserItems/film/UserData");
    bench.host.http.json(HttpMethod::Post, &report_path, 401, "{}");
    assert_eq!(sync(&bench, "pending"), json!({ "pushed": 0, "pulled": 0 }));
    assert_eq!(pending(&bench)[0]["positionTicks"], 3_000);
    let session = bench.host.ask(json!({ "domain": "session", "type": "current" }));
    assert_eq!(session["data"]["userId"], TEST_USER_ID, "{session}");
    // Le jeton revenu : la dernière position part, une fois.
    unseen(prefix, &bench, &["film"]);
    bench.host.http.json(HttpMethod::Post, &report_path, 204, "");
    let mut calls = Calls::start(&bench);
    assert_eq!(sync(&bench, "pending"), json!({ "pushed": 1, "pulled": 0 }));
    let requests = calls.take(&bench);
    assert_eq!(requests.len(), 2);
    assert_eq!(body(&requests[1])["PlaybackPositionTicks"], 3_000);
}
