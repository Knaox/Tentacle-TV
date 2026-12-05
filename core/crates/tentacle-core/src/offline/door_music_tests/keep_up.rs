//! La TENUE À JOUR des playlists gardées, tenue par le moteur (vague 4K, K-4/K-5), par la porte : allumée
//! par l'hôte, elle relève tout au démarrage — un titre AJOUTÉ à la playlist depuis se garde, un titre
//! resté en échec repart — puis un geste sur la playlist la relit après la rafale.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use super::kit::{Bench, FREE, transfer};
use crate::host::HttpResponse;
use crate::host::testing::FakeAnswer;
use crate::offline::door_engine_tests::kit::of_type;

pub(super) const P1: &str = "0000000000000000000000000000aaaa";

pub(super) fn id(n: u8) -> String {
    format!("{n:032x}")
}

fn track(n: u8) -> Value {
    json!({ "key": format!("jf:{}", id(n)), "jellyfinId": id(n), "title": format!("T{n}"),
        "artists": [{ "name": "A" }], "availability": "library", "durationMs": 20_000 })
}

fn item(n: u8) -> Value {
    json!({
        "trackKey": format!("jf:{}", id(n)), "origin": "library",
        "sourcePath": format!("/api/downloads/original/{}?mediaSourceId={}", id(n), id(n)),
        "variant": "original", "preset": null, "containerExt": "flac", "expectedSize": 3, "estimatedSize": null,
        "title": format!("T{n}"), "artist": "A", "album": null, "albumKey": null, "discNumber": null,
        "trackNumber": null, "durationMs": 20_000, "artworkPath": null, "trackJson": track(n).to_string(),
    })
}

pub(super) fn ok(reply: &Value) -> &Value {
    assert_eq!(reply["status"], "ok", "{reply}");
    &reply["data"]
}

pub(super) fn octave(bench: &Bench, mut intent: Value) -> Value {
    intent["domain"] = json!("octave");
    bench.host.ask(intent)
}

/// Le serveur, sa configuration déjà lue.
fn serve(bench: &Bench, entries: Rc<RefCell<Vec<u8>>>) -> Rc<RefCell<Vec<String>>> {
    let asked = serve_only(bench, entries);
    bench.host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    asked
}

/// Le serveur : la playlist (ses entrées d'aujourd'hui), le plan de chaque titre ; les adresses demandées.
pub(super) fn serve_only(bench: &Bench, entries: Rc<RefCell<Vec<u8>>>) -> Rc<RefCell<Vec<String>>> {
    let asked = Rc::new(RefCell::new(Vec::new()));
    let seen = asked.clone();
    bench.host.http.handle(move |request| -> Option<FakeAnswer> {
        let body = if request.url.ends_with("/api/config") {
            // Un serveur qui déclare la musique (et son hors ligne).
            json!({ "version": "1.50.0" })
        } else if request.url.contains("/api/account/abilities") {
            json!({ "keepOffline": true })
        } else if request.url.contains(&format!("/api/music/playlists/{P1}/enrich")) {
            // L'état d'Enrichir (M-18), lu AVEC la relecture quand le serveur déclare `music.enrich` : pas une
            // relecture de plus. Rien d'offert ici : la playlist se garde telle quelle.
            json!({ "playlistId": P1, "offered": false, "enabled": false, "preparing": false, "suggestions": [] })
        } else if request.url.contains(&format!("/api/music/playlists/{P1}")) {
            seen.borrow_mut().push(request.url.clone());
            let list: Vec<Value> = entries.borrow().iter().enumerate()
                .map(|(at, n)| json!({ "entryId": format!("e{n}"), "position": at, "track": track(*n) }))
                .collect();
            json!({ "jellyfinId": P1, "name": "Route", "entries": list })
        } else if request.url.contains("/api/music/offline/plan") {
            let wanted: Value = serde_json::from_slice(request.body.as_deref().unwrap_or(b"{}")).unwrap_or_default();
            let tracks: Vec<Value> = wanted["ids"].as_array().into_iter().flatten().filter_map(Value::as_str)
                .map(|id| json!({ "id": id, "variant": "original", "preset": null, "container": "flac",
                    "path": format!("/api/downloads/original/{id}?mediaSourceId={id}"), "expectedSize": 3, "estimatedSize": 3 }))
                .collect();
            json!({ "tracks": tracks, "refused": [] })
        } else {
            return None;
        };
        Some(Ok(HttpResponse { status: 200, headers: Vec::new(), body: body.to_string().into_bytes() }))
    });
    asked
}

fn surface() -> Value {
    json!({ "visible": true, "library": true, "externalFrom": null })
}

/// T1 gardé ; T2 arrivé abîmé (en échec) ; la playlist les retient tous deux.
pub(super) fn bench_with_kept() -> Bench {
    let bench = Bench::server();
    bench.open(json!({}));
    let collection = json!({ "key": format!("playlist:jf:{P1}"), "kind": "playlist", "title": "Route",
        "subtitle": null, "coverItemId": null, "trackKeys": [format!("jf:{}", id(1)), format!("jf:{}", id(2))] });
    let outcome = bench.ask(
        "musicEnqueue",
        json!({ "items": [item(1), item(2)], "freeBytes": FREE, "collection": collection }),
    );
    assert_eq!(outcome["accepted"], true, "{outcome}");
    // Le pilote va au bout de chaque titre (deux à la fois au plus) : chaque fin en lance un autre.
    let mut events = bench.events();
    while let Some(event) = of_type(&events, "transfer").first().map(|event| (*event).clone()) {
        events.retain(|known| known != &event);
        let (file, request) = transfer(std::slice::from_ref(&event));
        let more = if request["url"].as_str().is_some_and(|url| url.contains(&id(1))) {
            bench.deliver(file, &request, b"abc")
        } else {
            // Un fichier qui n'a pas la taille annoncée : un échec, pas une coupure (aucune relance seule).
            bench.deliver(file, &request, b"abcdef")
        };
        events.extend(more);
    }
    bench.events();
    bench
}

pub(super) fn statuses(bench: &Bench) -> Vec<(String, String)> {
    let listed = bench.ask("musicList", json!({}));
    let mut out: Vec<(String, String)> = listed["tracks"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|copy| {
            (
                copy["trackKey"].as_str().unwrap_or("").to_owned(),
                copy["status"].as_str().unwrap_or("").to_owned(),
            )
        })
        .collect();
    out.sort();
    out
}

#[test]
fn au_demarrage_un_titre_ajoute_se_garde_et_un_echec_repart() {
    let bench = bench_with_kept();
    assert!(
        statuses(&bench).contains(&(format!("jf:{}", id(2)), "error".to_owned())),
        "{:?}",
        statuses(&bench)
    );
    // Pendant que l'app était fermée, T3 est entré dans la playlist.
    let entries = Rc::new(RefCell::new(vec![1, 2, 3]));
    let asked = serve(&bench, entries);
    ok(&octave(
        &bench,
        json!({ "type": "offlineSyncAuto", "on": true, "surface": surface() }),
    ));
    bench.host.settle();
    assert_eq!(asked.borrow().len(), 1, "le relevé complet relit la playlist gardée");
    let now = statuses(&bench);
    let keys: Vec<&str> = now.iter().map(|(key, _)| key.as_str()).collect();
    assert!(
        keys.contains(&format!("jf:{}", id(3)).as_str()),
        "K-4 : T3 se garde : {now:?}"
    );
    assert!(
        !now.contains(&(format!("jf:{}", id(2)), "error".to_owned())),
        "K-5 : T2 n'est plus en échec, il repart : {now:?}"
    );
    // La playlist gardée retient maintenant ses trois titres.
    let listed = bench.ask("musicList", json!({}));
    let held = &listed["collections"][0]["trackKeys"];
    assert_eq!(held.as_array().map(Vec::len), Some(3), "{held}");
}

#[test]
fn un_geste_sur_la_playlist_la_relit_apres_la_rafale_une_seule_fois() {
    let bench = bench_with_kept();
    let entries = Rc::new(RefCell::new(vec![1, 2]));
    let asked = serve(&bench, entries.clone());
    ok(&octave(
        &bench,
        json!({ "type": "offlineSyncAuto", "on": true, "surface": surface() }),
    ));
    bench.host.settle();
    let after_start = asked.borrow().len();
    // Deux ajouts de suite depuis l'appareil (« Ajouter à la playlist ») : une seule relecture, 2 s après.
    entries.borrow_mut().push(4);
    ok(&octave(
        &bench,
        json!({ "type": "offlineSyncSignal", "playlistId": P1 }),
    ));
    ok(&octave(
        &bench,
        json!({ "type": "offlineSyncSignal", "playlistId": P1 }),
    ));
    bench.host.advance(1_000);
    assert_eq!(asked.borrow().len(), after_start, "pas avant la fin de la rafale");
    bench.host.advance(1_500);
    assert_eq!(asked.borrow().len(), after_start + 1, "une seule relecture");
    let keys: Vec<String> = statuses(&bench).into_iter().map(|(key, _)| key).collect();
    assert!(
        keys.contains(&format!("jf:{}", id(4))),
        "K-4 : le titre ajouté se garde : {keys:?}"
    );
}

#[test]
fn reglage_coupe_ou_session_de_profil_rien_ne_part() {
    let bench = bench_with_kept();
    let asked = serve(&bench, Rc::new(RefCell::new(vec![1, 2, 3])));
    ok(&octave(
        &bench,
        json!({ "type": "offlineSyncAuto", "on": false, "surface": surface() }),
    ));
    let no_library = json!({ "visible": true, "library": false, "externalFrom": null });
    ok(&octave(
        &bench,
        json!({ "type": "offlineSyncAuto", "on": true, "surface": no_library }),
    ));
    bench.host.advance(5_000);
    assert!(asked.borrow().is_empty());
}

/// Un titre de l'extension, tel que ses attentes le décrivent.
fn sillon(id: &str) -> Value {
    json!({ "key": format!("ext:sillon:{id}"), "title": format!("S {id}"), "artists": [{ "name": "A" }],
        "external": { "pluginId": "sillon", "id": id }, "availability": "cache", "durationMs": 20_000 })
}

#[test]
fn un_titre_de_l_extension_ajoute_a_une_playlist_gardee_se_garde_meme_si_elle_en_tient_deja_un() {
    let bench = Bench::server();
    bench.open(json!({}));
    // La playlist gardée tient T1 et un titre de Sillon encore en attente (déjà gardé).
    let mut kept_ext = item(1);
    kept_ext["trackKey"] = json!("ext:sillon:ytm:t:old");
    kept_ext["origin"] = json!("external");
    kept_ext["sourcePath"] = json!("/api/plugins/sillon/music/offline/ytm%3At%3Aold");
    kept_ext["expectedSize"] = json!(null);
    kept_ext["estimatedSize"] = json!(10);
    kept_ext["trackJson"] = json!(sillon("ytm:t:old").to_string());
    let collection = json!({ "key": format!("playlist:jf:{P1}"), "kind": "playlist", "title": "Route",
        "subtitle": null, "coverItemId": null, "trackKeys": [format!("jf:{}", id(1)), "ext:sillon:ytm:t:old"] });
    let outcome = bench.ask(
        "musicEnqueue",
        json!({ "items": [item(1), kept_ext], "freeBytes": FREE, "collection": collection }),
    );
    assert_eq!(outcome["accepted"], true, "{outcome}");
    bench.events();
    let asked = serve(&bench, Rc::new(RefCell::new(vec![1])));
    let music = json!({ "search": "/music/search", "resolve": "/music/resolve", "pending": "/music/pending", "offline": "/music/offline", "rights": "/music/rights" });
    let active = json!([{ "pluginId": "sillon", "name": "Sillon", "configEnabled": true, "music": music }]);
    bench.host.http.json(
        crate::host::HttpMethod::Get,
        "/api/plugins/active",
        200,
        &active.to_string(),
    );
    // Ses attentes pour cette playlist : l'ancien (toujours en route) et le NOUVEAU, ajouté en tête.
    let pending = json!({ "items": [
        { "operationId": "o0", "kind": "playlistAdd", "playlistId": P1, "position": 1, "externalId": "ytm:t:old",
          "state": "pending", "createdAt": 1, "track": sillon("ytm:t:old") },
        { "operationId": "o1", "kind": "playlistAdd", "playlistId": P1, "position": 0, "externalId": "ytm:t:new",
          "state": "pending", "createdAt": 2, "track": sillon("ytm:t:new") },
    ] });
    bench.host.http.json(
        crate::host::HttpMethod::Get,
        "/api/plugins/sillon/music/pending",
        200,
        &pending.to_string(),
    );
    let surface = json!({ "visible": true, "library": true, "externalFrom": "sillon" });
    ok(&octave(
        &bench,
        json!({ "type": "offlineSyncAuto", "on": true, "surface": surface }),
    ));
    bench.host.settle();
    assert_eq!(
        asked.borrow().len(),
        1,
        "la playlist qui tient un titre d'ailleurs n'est plus ignorée"
    );
    let keys: Vec<String> = statuses(&bench).into_iter().map(|(key, _)| key).collect();
    assert!(
        keys.contains(&"ext:sillon:ytm:t:new".to_owned()),
        "K-4 : le titre de Sillon se garde : {keys:?}"
    );
    assert!(
        keys.contains(&"ext:sillon:ytm:t:old".to_owned()),
        "l'attente encore là reste gardée : {keys:?}"
    );
    let listed = bench.ask("musicList", json!({}));
    let held: Vec<&str> = listed["collections"][0]["trackKeys"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    assert_eq!(
        held,
        [
            "ext:sillon:ytm:t:new",
            format!("jf:{}", id(1)).as_str(),
            "ext:sillon:ytm:t:old"
        ],
        "dans l'ordre montré"
    );
}
