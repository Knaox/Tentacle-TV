//! Le diagnostic d'un échec de lecture, éprouvé PAR LA PORTE : ce qu'un client sans Rust demande,
//! dans l'ordre où il le demande.

use serde_json::{Value, json};

use super::door_net_testing::both_modes;
use super::door_testing::ask;

fn data(intent: Value) -> Value {
    let kind = intent["type"].clone();
    let reply = ask(intent);
    assert_eq!(reply["status"], "ok", "{reply}");
    assert_eq!(reply["type"], kind);
    reply["data"].clone()
}

#[test]
fn a_failed_stream_goes_from_the_report_to_the_message() {
    let scene = json!({ "started": true, "transcoding": true, "hasStreamUrl": true, "hasSourceUrl": true });
    let env = json!({ "app": "Tentacle mobile 1.41.0", "transcodeAllowed": true });
    let report = json!({ "from": "engine", "failure": { "engine": "mpv", "code": "loading failed" } });
    let plan = data(json!({ "domain": "playback", "type": "planPlaybackDiagnosis",
        "report": report, "scene": scene, "env": env }));
    assert_eq!(
        (&plan["probeServers"], &plan["probeStream"], &plan["probeSource"]),
        (&json!(true), &json!(true), &json!(true))
    );
    // Le plan revient tel quel, avec ce que les sondes ont rapporté.
    let failure = data(
        json!({ "domain": "playback", "type": "finishPlaybackDiagnosis", "input": {
        "plan": plan, "scene": scene, "env": env, "reachability": "ok",
        "stream": { "status": 500 }, "source": { "answered": true } } }),
    );
    assert_eq!(failure["cause"], "transcodeFailed");
    assert_eq!(failure["context"], "playbackStopped");
    let model = data(json!({ "domain": "playback", "type": "describeProblem", "input": {
        "cause": failure["cause"], "context": failure["context"], "details": failure["details"],
        "availability": { "canLowerQuality": true } } }));
    assert_eq!(model["code"], "playbackStopped/transcodeFailed");
    assert!(model["actions"].as_array().is_some_and(|actions| !actions.is_empty()));
    // « Détails » et « Copier » : des clés à traduire, une valeur peut en être une.
    let lines = data(json!({ "domain": "playback", "type": "problemLines", "model": model }));
    assert_eq!(lines["copy"][0], json!({ "key": model["titleKey"], "values": {} }));
    assert_eq!(lines["copy"][1]["key"], model["reasonKey"]);
    let details = lines["details"].as_array().expect("des détails");
    assert_eq!(lines["copy"].as_array().map(Vec::len), Some(details.len() + 2));
    assert!(details.contains(&json!({ "key": "errors:detailStream",
        "values": { "stream": { "kind": "key", "value": "errors:streamTranscode" } } })));
    assert!(details.contains(&json!({ "key": "errors:detailHttp",
        "values": { "status": { "kind": "text", "value": "500" } } })));
}

#[test]
fn a_page_says_its_refusal() {
    let model = data(
        json!({ "domain": "playback", "type": "pageProblem", "code": "jellyfin_not_found",
        "availability": { "canGoBack": true } }),
    );
    assert_eq!(model["cause"], "itemNotFound");
    assert_eq!(model["presentation"], "screen");
}

/// Sans serveur Tentacle, ce qui ne répond pas est Jellyfin : la porte le sait seule, le client ne le dit pas.
#[test]
fn in_direct_a_failure_names_jellyfin() {
    let page = json!({ "type": "pageProblem", "code": "unreachable" });
    let failure = json!({ "type": "describeProblem",
        "input": { "cause": "serverUnreachable", "context": "playbackStopped" } });
    for (mode, cause) in both_modes()
        .into_iter()
        .zip(["jellyfinUnreachable", "serverUnreachable"])
    {
        assert_eq!(mode.ask(page.clone())["cause"], cause, "{}", mode.name);
        assert_eq!(mode.ask(failure.clone())["cause"], cause, "{}", mode.name);
    }
}

#[test]
fn a_probe_follows_the_hls_lists_to_the_first_segment() {
    assert_eq!(
        data(json!({ "domain": "playback", "type": "streamProbeLimits" })),
        json!({ "timeoutMs": 5000, "depth": 3 })
    );
    let url = "https://jellyfin.test/videos/1/master.m3u8?x=1";
    assert_eq!(
        data(json!({ "domain": "playback", "type": "streamProbeNext", "url": url })),
        json!({ "playlist": true, "next": null })
    );
    assert_eq!(
        data(json!({ "domain": "playback", "type": "streamProbeNext", "url": url,
            "body": "#EXTM3U\n#EXT-X-STREAM-INF:BANDWIDTH=1\nmain.m3u8" })),
        json!({ "playlist": true, "next": "https://jellyfin.test/videos/1/main.m3u8" })
    );
    assert_eq!(
        data(json!({ "domain": "playback", "type": "streamProbeNext",
            "url": "https://jellyfin.test/videos/1/0.ts", "contentType": "video/mp2t", "body": "main.m3u8" })),
        json!({ "playlist": false, "next": null })
    );
}

#[test]
fn the_gestures_of_a_failure_know_where_to_go() {
    let presets = json!([{ "key": "direct", "bitrate": null }, { "key": "1080p", "bitrate": 8e6 },
        { "key": "720p", "bitrate": 4e6 }]);
    let tier = |current: &str| {
        data(json!({ "domain": "playback", "type": "lowerQualityTier", "presets": presets, "currentKey": current }))
    };
    assert_eq!((tier("direct"), tier("720p")), (json!("1080p"), Value::Null));
    let next = |sources: Value| {
        data(json!({ "domain": "playback", "type": "nextVersion", "sources": sources, "currentId": "a" }))
    };
    assert_eq!(next(json!([{ "Id": "a" }, { "Id": "b" }])), json!("b"));
    assert_eq!(next(json!([{ "Id": "a" }])), Value::Null);
    let lost = |input: Value| data(json!({ "domain": "playback", "type": "mpvStreamLost", "input": input }));
    let direct = |end: f64| json!({ "transcoding": false, "cacheEof": true, "cacheEndS": end, "durationS": 6000 });
    assert_eq!(
        (lost(direct(1200.0)), lost(direct(6000.0))),
        (json!(true), json!(false))
    );
}
