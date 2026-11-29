//! Les side-cars de sous-titres, par la porte, dans les deux modes : le cœur
//! demande lui-même ce qui manque, l'écrit à côté du média, et le dit — une
//! piste qui n'arrive pas ne casse rien et se redemande.

use serde_json::{Value, json};

use super::kit::{Bench, enter_profile, original, source, transfer, types};
use super::sync::{Calls, modes, told};
use crate::host::HttpMethod;
use crate::host::testing::TEST_TOKEN;
use crate::offline::engine::files::FileStore;

/// Un Original gardé avec deux sous-titres texte et un sous-titre IMAGE.
fn with_subtitles(item_id: &str) -> Value {
    let mut item = original(item_id, 4);
    item["subtitles"] = json!([
        { "index": 2, "format": "srt", "langTag": "fre" },
        { "index": 3, "format": "ass", "langTag": "eng-forced" },
        { "index": 4, "format": "pgs", "langTag": "ger" },
    ]);
    item
}

fn stream(prefix: &str, index: i64, format: &str) -> String {
    format!("{prefix}/Videos/film/ms1/Subtitles/{index}/Stream.{format}")
}

fn fetch(bench: &Bench, file: i64) -> Value {
    bench.ask("fetchSubtitles", json!({ "fileId": file }))
}

#[test]
fn the_core_fetches_the_missing_subtitles_itself_and_asks_again_only_for_what_is_missing() {
    for (bench, prefix) in modes() {
        bench.open(json!({}));
        let file = bench.keep(with_subtitles("film"));
        // Le média est remis au pilote D'ABORD ; ses à-côtés viennent pendant qu'il avance.
        let (_, request) = transfer(&bench.events());
        let french = "1\n00:00:01,000 --> 00:00:02,000\nBonjour\n";
        bench
            .host
            .http
            .json(HttpMethod::Get, &stream(prefix, 2, "srt"), 200, french);
        let mut calls = Calls::start(&bench);
        let report = fetch(&bench, file);
        // Le sous-titre image ne se convertit pas en texte ; l'anglais n'est pas venu (réseau muet).
        assert_eq!(
            report,
            json!({ "available": 1, "expected": 3, "missed": [
                { "index": 4.0, "langTag": "ger", "reason": "format" },
                { "index": 3.0, "langTag": "eng-forced", "reason": "fetch" },
            ] })
        );
        let requests = calls.take(&bench);
        assert_eq!(told(&requests)[0], (HttpMethod::Get, stream(prefix, 2, "srt")));
        // Au nom de l'utilisateur de la session ; le jeton en en-tête, jamais dans l'adresse.
        let carried = requests[0].headers.iter().any(|(_, value)| value.contains(TEST_TOKEN));
        assert!(carried && !requests[0].url.contains(TEST_TOKEN));
        assert_eq!(
            bench.files.text("/racine/media/film/subs/2-fre.srt").as_deref(),
            Some(french)
        );
        assert_eq!(types(&bench.events()), ["changed"]);
        let entry = bench.state("film");
        assert_eq!(
            (&entry["subtitlesDone"], &entry["subtitlesExpected"]),
            (&json!(1), &json!(3))
        );

        // Le serveur a fini d'extraire l'autre : seule la piste manquante est redemandée.
        bench
            .host
            .http
            .json(HttpMethod::Get, &stream(prefix, 3, "ass"), 200, "[Script Info]\n");
        calls.take(&bench);
        let report = fetch(&bench, file);
        assert_eq!(
            (&report["available"], report["missed"].as_array().map(Vec::len)),
            (&json!(2), Some(1))
        );
        assert_eq!(told(&calls.take(&bench)), [(HttpMethod::Get, stream(prefix, 3, "ass"))]);
        assert_eq!(types(&bench.events()), ["changed"]);
        // Tout est là : rien à demander, rien à annoncer.
        assert_eq!(fetch(&bench, file)["available"], 2);
        assert!(calls.take(&bench).is_empty());
        assert!(bench.events().is_empty());

        // Le média arrivé, le lecteur trouve ses side-cars à côté.
        bench.deliver(file, &request, b"film");
        assert_eq!(
            source(&bench, "film")["subtitleFiles"],
            json!([
                { "absolutePath": "/racine/media/film/subs/2-fre.srt", "fileName": "2-fre.srt" },
                { "absolutePath": "/racine/media/film/subs/3-eng-forced.ass", "fileName": "3-eng-forced.ass" },
            ])
        );
    }
}

#[test]
fn an_empty_or_refused_answer_is_a_miss_and_never_a_file() {
    let (bench, prefix) = (Bench::server(), "/api/jellyfin");
    bench.open(json!({}));
    let file = bench.keep(with_subtitles("film"));
    bench.events();
    // Un corps vide, un refus : le side-car n'est pas écrit — il se redemandera.
    bench
        .host
        .http
        .json(HttpMethod::Get, &stream(prefix, 2, "srt"), 200, "");
    bench
        .host
        .http
        .json(HttpMethod::Get, &stream(prefix, 3, "ass"), 404, "{}");
    let report = fetch(&bench, file);
    assert_eq!(report["available"], 0);
    assert_eq!(report["missed"].as_array().map(Vec::len), Some(3));
    assert!(!bench.files.exists("/racine/media/film/subs/2-fre.srt"));
    // « Jamais tenté » devient « tenté, rien n'est venu » : la liste est à relire.
    assert_eq!(types(&bench.events()), ["changed"]);
    assert_eq!(bench.state("film")["subtitlesDone"], 0);
}

#[test]
fn nothing_is_fetched_without_a_list_nor_for_a_profile_nor_before_the_opening() {
    let bench = Bench::server();
    let closed = bench.reply("fetchSubtitles", json!({ "fileId": 1 }));
    assert_eq!(closed, json!({ "status": "refused", "code": "offline_closed" }));
    bench.open(json!({}));
    assert_eq!(
        bench.reply("fetchSubtitles", json!({ "fileId": 404 }))["code"],
        "offline_unknown_file"
    );
    // Un titre gardé sans sous-titres prévus : rien à demander.
    let plain = bench.keep(original("nu", 4));
    bench.events();
    let mut calls = Calls::start(&bench);
    assert_eq!(
        fetch(&bench, plain),
        json!({ "available": 0, "expected": 0, "missed": [] })
    );
    assert!(calls.take(&bench).is_empty());
    assert!(bench.events().is_empty());
    assert_eq!(bench.state("nu")["subtitlesDone"], json!(null));

    let file = bench.keep(with_subtitles("film"));
    enter_profile(&bench);
    let refused = bench.reply("fetchSubtitles", json!({ "fileId": file }));
    assert_eq!(
        refused,
        json!({ "status": "refused", "code": "offline_profile_session" })
    );
}
