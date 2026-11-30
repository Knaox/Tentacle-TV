//! Le hors ligne de la vague 4I, EN DIRECT contre le Jellyfin jetable du banc : un ÉPISODE (trickplay,
//! personnes) gardé, sa PHOTO prise par le moteur (fiche, série, saison, images, personnes, planches,
//! passages), puis le mode hors ligne MANUEL — et la séance d'une lecture gardée jouée par la porte,
//! comme le lecteur la joue : `localSource`, `watchItem`, `ficheView`, `loadSegments`, `trickplayFrame`,
//! `savePlaybackState`. I-11 : aucune requête ne part pendant ce temps (le relevé : lancer avec
//! `TENTACLE_NET_TRACE=1` et compter les lignes `[net]` entre les deux bornes `=== relevé`). I-13 : la
//! réponse de `localSource`, en ligne puis hors ligne, mesurée. Coupé sans `TENTACLE_LIVE=1`.

mod live;

use std::time::{Duration, Instant};

use live::http;
use serde_json::{Value, json};

fn offline(kind: &str, fields: Value) -> Value {
    let mut intent = json!({ "domain": "offline", "type": kind });
    if let (Some(intent), Some(fields)) = (intent.as_object_mut(), fields.as_object()) {
        intent.extend(fields.clone());
    }
    live::ask(&intent)
}

/// Le pilote : un transfert demandé, fait d'un trait, rapporté au moteur (comme `live_offline.rs`).
fn drive(file_id: &Value, request: &Value) {
    let headers: Vec<(String, String)> = request["headers"]
        .as_object()
        .map(|all| {
            all.iter()
                .map(|(k, v)| (k.clone(), v.as_str().unwrap_or("").to_owned()))
                .collect()
        })
        .unwrap_or_default();
    let url = request["url"].as_str().expect("une adresse");
    let reply = http::request_with("GET", url, None, None, &headers);
    let part = request["partPath"].as_str().expect("un .part");
    if let Some(parent) = std::path::Path::new(part).parent() {
        std::fs::create_dir_all(parent).expect("dossier du .part");
    }
    std::fs::write(part, &reply.body).expect("écrire le .part");
    let bytes = reply.body.len();
    for intent in [
        json!({ "domain": "offline", "type": "driverHeaders", "fileId": file_id, "status": reply.status }),
        json!({ "domain": "offline", "type": "driverTotal", "fileId": file_id, "totalBytes": bytes }),
        json!({ "domain": "offline", "type": "driverBytes", "fileId": file_id, "bytes": bytes }),
        json!({ "domain": "offline", "type": "driverOutcome", "fileId": file_id, "outcome": { "kind": "done", "status": reply.status } }),
    ] {
        let _ = live::ask(&intent);
    }
}

fn keep(engine: &live::Engine, item_id: &str) -> Value {
    let deadline = Instant::now() + Duration::from_secs(120);
    while Instant::now() < deadline {
        if let Some(event) = engine.wait_event(Duration::from_millis(500), |e| e["domain"] == "offline") {
            match event["type"].as_str() {
                Some("transfer") => drive(&event["fileId"], &event["request"]),
                Some("finalize") => {
                    let _ = live::ask(
                        &json!({ "domain": "offline", "type": "finalized", "fileId": event["fileId"], "verdict": "ok" }),
                    );
                }
                _ => {}
            }
        }
        let state = offline("stateForItem", json!({ "itemId": item_id }));
        if state["data"].to_string().contains("\"complete\"") {
            return state["data"].clone();
        }
    }
    offline("stateForItem", json!({ "itemId": item_id }))["data"].clone()
}

/// Ce que la photo a rangé sous `meta/<id>/` (et le nombre de photos de personnes).
fn photo(root: &std::path::Path, item_id: &str) -> (Vec<String>, usize, usize) {
    let dir = root.join("meta").join(item_id);
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .map(|entries| {
            entries
                .filter_map(|e| e.ok())
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    let tiles = walk(&dir.join("trickplay"));
    let people = std::fs::read_dir(root.join("meta").join("people")).map_or(0, |entries| entries.count());
    (names, tiles, people)
}

fn walk(dir: &std::path::Path) -> usize {
    std::fs::read_dir(dir).map_or(0, |entries| {
        entries
            .filter_map(|e| e.ok())
            .map(|e| if e.path().is_dir() { walk(&e.path()) } else { 1 })
            .sum()
    })
}

fn timed(label: &str, intent: Value) -> Value {
    let started = Instant::now();
    let reply = live::ask(&intent);
    live::report(&format!(
        "{label} : {} en {:.1} ms",
        live::code(&reply),
        started.elapsed().as_secs_f64() * 1000.0
    ));
    reply
}

#[test]
fn un_episode_garde_se_lit_hors_ligne_comme_en_ligne_sans_rien_envoyer() {
    let Some(banc) = live::banc() else { return };
    let engine = live::Engine::start("offline-read", "desktop");
    live::login_direct(&banc, &banc.user, &banc.password);
    let root = engine.database.parent().expect("dossier").join("media");
    std::fs::create_dir_all(&root).expect("volume des médias");
    let opened = offline(
        "engineOpen",
        json!({ "dbPath": root.join("offline.db"), "mediaRoot": root }),
    );
    assert_eq!(live::code(&opened), "ok", "{opened}");
    let _ = offline("keepCapabilities", json!({ "refresh": true }));

    let search = format!(
        "{}/Items?userId={}&Recursive=true&IncludeItemTypes=Episode&Fields=MediaSources,Trickplay,People&Limit=50",
        banc.jellyfin, banc.user_id
    );
    let episodes = http::get(&search, Some(&banc.token)).json();
    let episode = episodes["Items"]
        .as_array()
        .and_then(|all| {
            all.iter()
                .find(|e| e["Trickplay"].is_object() && e["People"].is_array())
                .cloned()
        })
        .expect("un épisode du banc avec trickplay et personnes");
    let item_id = episode["Id"].as_str().expect("un id").to_owned();
    // Le geste « garder » du bureau : le cœur lit le titre lui-même, le met en file, et prend sa PHOTO.
    let kept = offline(
        "keepTitle",
        json!({ "itemId": item_id, "variant": "original", "freeBytes": 50_000_000_000_u64 }),
    );
    assert_eq!(live::code(&kept), "ok", "{kept}");
    let state = keep(&engine, &item_id);
    assert!(state.to_string().contains("\"complete\""), "{state}");

    // La photo : prise par le moteur en même temps que le transfert — on lui laisse 60 s.
    let deadline = Instant::now() + Duration::from_secs(60);
    while Instant::now() < deadline && !root.join("meta").join(&item_id).join("segments.json").exists() {
        std::thread::sleep(Duration::from_millis(250));
    }
    std::thread::sleep(Duration::from_secs(2));
    let (names, tiles, people) = photo(&root, &item_id);
    live::report(&format!(
        "photo : {names:?}, {tiles} planche(s), {people} photo(s) de personne"
    ));
    for wanted in ["item.json", "series.json", "season.json", "segments.json"] {
        assert!(names.iter().any(|name| name == wanted), "{wanted} manque : {names:?}");
    }
    assert!(tiles > 0 && people > 0, "planches et personnes");

    timed(
        "localSource EN LIGNE",
        json!({ "domain": "offline", "type": "localSource", "itemId": item_id }),
    );

    // Le passage au mode manuel pose d'abord l'INSTANTANÉ de l'en ligne (resynchronisation, « Reprendre ») :
    // ses requêtes partent AVANT le silence, hors de la fenêtre du relevé.
    let manual = timed(
        "setManual",
        json!({ "domain": "connectivity", "type": "setManual", "on": true }),
    );
    assert_eq!(live::code(&manual), "ok");
    eprintln!("=== relevé I-11 : début (mode hors ligne manuel, serveur joignable) ===");
    let source = timed(
        "localSource HORS LIGNE",
        json!({ "domain": "offline", "type": "localSource", "itemId": item_id }),
    );
    assert!(source["data"]["absolutePath"].is_string(), "{source}");
    let watch = timed(
        "watchItem",
        json!({ "domain": "playback", "type": "watchItem", "itemId": item_id }),
    );
    assert_eq!(live::code(&watch), "ok", "{watch}");
    assert!(watch["data"]["trickplay"].is_object(), "le trickplay est là hors ligne");
    let fiche = timed(
        "ficheView",
        json!({ "domain": "library", "type": "ficheView", "itemId": item_id }),
    );
    assert_eq!(live::code(&fiche), "ok", "{fiche}");
    live::report(&format!(
        "fiche hors ligne : résumé {}, {} personne(s), photo de la 1re : {}",
        fiche["data"]["overview"].is_string(),
        fiche["data"]["people"].as_array().map_or(0, Vec::len),
        fiche["data"]["people"][0]["imageUrl"]
            .as_str()
            .map_or("aucune", |url| if url.starts_with("file://") {
                "locale"
            } else {
                "AUTRE"
            }),
    ));
    let series = episode["SeriesId"].as_str().unwrap_or_default();
    let season = episode["SeasonId"].as_str().unwrap_or_default();
    let row = json!({ "kind": "episodes", "seriesId": series, "seasonId": season });
    let rows = timed(
        "ficheRow episodes",
        json!({ "domain": "library", "type": "ficheRow", "row": row }),
    );
    assert_eq!(live::code(&rows), "ok", "{rows}");
    let segments = timed(
        "loadSegments",
        json!({ "domain": "playback", "type": "loadSegments", "itemId": item_id }),
    );
    assert_eq!(live::code(&segments), "ok", "{segments}");
    let frame = timed(
        "trickplayFrame",
        json!({ "domain": "playback", "type": "trickplayFrame", "itemId": item_id, "selection": watch["data"]["trickplay"], "positionMs": 60_000 }),
    );
    let url = frame["data"]["url"].as_str().unwrap_or_default().to_owned();
    assert!(url.starts_with("file://"), "planche locale : {frame}");
    for seconds in [10_i64, 20, 30] {
        let ticks = seconds * 10_000_000;
        offline(
            "savePlaybackState",
            json!({ "itemId": item_id, "positionTicks": ticks, "played": false, "queueForSync": true }),
        );
    }
    let resume = timed(
        "homeResume (non servi)",
        json!({ "domain": "library", "type": "homeResume" }),
    );
    assert_eq!(live::code(&resume), "unreachable", "{resume}");
    eprintln!("=== relevé I-11 : fin ===");

    live::ok(&json!({ "domain": "connectivity", "type": "setManual", "on": false }));
}
