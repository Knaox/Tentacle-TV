//! Le hors ligne EN DIRECT (films), par la porte, contre le Jellyfin jetable du banc : le droit de garder,
//! le moteur des transferts, l'ORIGINAL d'un film puis son ALLÉGÉ (transcodé par Jellyfin). L'essai joue
//! le pilote natif : il télécharge ce que le moteur demande (`transfer`), rend compte, et à la `finalize` il
//! vérifie le fichier par ffprobe — un vrai verdict. Coupé sans `TENTACLE_LIVE=1`.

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

/// Le pilote : un transfert demandé, fait d'un trait, rapporté au moteur.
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
    live::report(&format!(
        "pilote : {} {} → {bytes} octets",
        reply.status, reply.content_type
    ));
    for intent in [
        json!({ "domain": "offline", "type": "driverHeaders", "fileId": file_id, "status": reply.status }),
        json!({ "domain": "offline", "type": "driverTotal", "fileId": file_id, "totalBytes": bytes }),
        json!({ "domain": "offline", "type": "driverBytes", "fileId": file_id, "bytes": bytes }),
        json!({ "domain": "offline", "type": "driverOutcome", "fileId": file_id, "outcome": { "kind": "done", "status": reply.status } }),
    ] {
        let _ = live::ask(&intent);
    }
}

/// Le remux natif, joué : ffprobe dit si le fichier est une vidéo avec du son.
fn finalize(file_id: &Value, path: &str) {
    let probe = std::process::Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-show_entries",
            "stream=codec_type",
            "-of",
            "csv=p=0",
            path,
        ])
        .output();
    let streams = probe
        .map(|out| String::from_utf8_lossy(&out.stdout).to_string())
        .unwrap_or_default();
    let verdict = match (streams.contains("video"), streams.contains("audio")) {
        (true, true) => "ok",
        (true, false) => "noaudio",
        _ => "unusable",
    };
    live::report(&format!(
        "finalisation : flux [{}] → {verdict}",
        streams.trim().replace('\n', ",")
    ));
    let _ = live::ask(&json!({ "domain": "offline", "type": "finalized", "fileId": file_id, "verdict": verdict }));
}

/// Fait tourner le pilote jusqu'à ce que le titre soit gardé (ou 90 s).
fn keep(engine: &live::Engine, item_id: &str) -> Value {
    let deadline = Instant::now() + Duration::from_secs(90);
    while Instant::now() < deadline {
        if let Some(event) = engine.wait_event(Duration::from_millis(500), |e| e["domain"] == "offline") {
            match event["type"].as_str() {
                Some("transfer") => drive(&event["fileId"], &event["request"]),
                Some("finalize") => finalize(&event["fileId"], event["path"].as_str().unwrap_or("")),
                Some("unexpected") => live::report(&format!("moteur : imprévu {}", event["context"])),
                _ => {}
            }
        }
        let state = offline("stateForItem", json!({ "itemId": item_id }));
        let text = state["data"].to_string();
        if text.contains("\"complete\"") || text.contains("\"done\"") || text.contains("\"failed\"") {
            return state["data"].clone();
        }
    }
    offline("stateForItem", json!({ "itemId": item_id }))["data"].clone()
}

#[test]
fn direct_offline_keeps_the_original_and_the_light_version_of_a_film() {
    let Some(banc) = live::banc() else { return };
    let engine = live::Engine::start("offline", "mobile");
    live::login_direct(&banc, &banc.user, &banc.password);

    let root = engine.database.parent().expect("dossier").join("media");
    std::fs::create_dir_all(&root).expect("volume des médias");
    let opened = offline(
        "engineOpen",
        json!({ "dbPath": root.join("offline.db"), "mediaRoot": root }),
    );
    assert_eq!(live::code(&opened), "ok", "le moteur des transferts s'ouvre : {opened}");

    let rights = offline("keepCapabilities", json!({ "refresh": true }));
    live::report(&format!(
        "offline/keepCapabilities : {} {}",
        live::code(&rights),
        rights["data"]["capabilities"]
    ));
    assert_eq!(live::code(&rights), "ok");

    let search = format!(
        "{}/Items?userId={}&Recursive=true&IncludeItemTypes=Movie&searchTerm=00&SortBy=SortName&Fields=MediaSources",
        banc.jellyfin, banc.user_id
    );
    let films = http::get(&search, Some(&banc.token)).json();
    let film = films["Items"][0].clone();
    let item_id = film["Id"].as_str().expect("un film du banc").to_owned();
    let source_id = film["MediaSources"][0]["Id"].clone();
    for variant in ["original", "light"] {
        let item = json!({
            "itemId": item_id, "mediaSourceId": source_id, "variant": variant, "preset": if variant == "light" { json!("p720") } else { json!(null) },
            "containerExt": "mp4", "kind": "movie", "title": film["Name"], "runtimeTicks": film["RunTimeTicks"], "autoDeleteAfterWatch": false
        });
        let queued = offline("enqueue", json!({ "items": [item], "freeBytes": 50_000_000_000_u64 }));
        live::report(&format!("offline/enqueue {variant} : {}", live::code(&queued)));
        assert_eq!(live::code(&queued), "ok", "{queued}");
        let state = keep(&engine, &item_id);
        live::report(&format!("état après {variant} : {state}"));
        let listed = offline("list", json!({}));
        live::report(&format!(
            "offline/list : {} entrée(s)",
            listed["data"].as_array().map_or(0, Vec::len)
        ));
        assert!(
            !state.to_string().contains("\"failed\""),
            "{variant} : le transfert échoue : {state}"
        );
        let kept = root.join(state["relPath"].as_str().expect("le chemin gardé"));
        let probe = std::process::Command::new("ffprobe")
            .args([
                "-v",
                "error",
                "-show_entries",
                "stream=codec_type,codec_name",
                "-of",
                "csv=p=0",
            ])
            .arg(&kept)
            .output()
            .map(|out| String::from_utf8_lossy(&out.stdout).trim().replace('\n', " "))
            .unwrap_or_default();
        live::report(&format!(
            "fichier gardé ({variant}) : {} octets, flux [{probe}]",
            std::fs::metadata(&kept).map_or(0, |m| m.len())
        ));
        assert!(
            probe.contains("video") && probe.contains("audio"),
            "{variant} : le fichier gardé se lit (vidéo + son)"
        );
        if variant == "original" {
            let removable: Vec<Value> = listed["data"].as_array().cloned().unwrap_or_default();
            for entry in removable {
                let _ = offline("remove", json!({ "fileId": entry["id"].clone() }));
            }
        }
    }

    // Avec le serveur de banc : l'Allégé est PRÉPARÉ par le serveur (`offline.serverPrepare`).
    live::ok(&json!({ "domain": "session", "type": "logout" }));
    live::login_server(&banc, &banc.user, &banc.password);
    let rights = offline("keepCapabilities", json!({ "refresh": true }));
    live::report(&format!(
        "offline/keepCapabilities (serveur) : {} {}",
        live::code(&rights),
        rights["data"]["capabilities"]
    ));
    let second = films["Items"][1].clone();
    let second_id = second["Id"].as_str().expect("un second film").to_owned();
    let item = json!({
        "itemId": second_id, "mediaSourceId": second["MediaSources"][0]["Id"], "variant": "light", "preset": "p720",
        "containerExt": "mp4", "kind": "movie", "title": second["Name"], "runtimeTicks": second["RunTimeTicks"], "autoDeleteAfterWatch": false
    });
    let queued = offline("enqueue", json!({ "items": [item], "freeBytes": 50_000_000_000_u64 }));
    live::report(&format!("offline/enqueue light (serveur) : {}", live::code(&queued)));
    let state = keep(&engine, &second_id);
    let kept = root.join(state["relPath"].as_str().unwrap_or("-"));
    let probe = std::process::Command::new("ffprobe")
        .args(["-v", "error", "-show_entries", "stream=codec_type", "-of", "csv=p=0"])
        .arg(&kept)
        .output()
        .map(|out| String::from_utf8_lossy(&out.stdout).trim().replace('\n', " "))
        .unwrap_or_default();
    live::report(&format!(
        "Allégé préparé par le serveur : erreur {} ; flux [{probe}]",
        state["errorCode"]
    ));
    assert!(
        probe.contains("video") && probe.contains("audio"),
        "serveur : l'Allégé gardé se lit"
    );
    let _ = offline("engineClose", json!({}));
}
