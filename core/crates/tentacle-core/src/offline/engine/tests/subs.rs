//! Les side-cars de sous-titres (`subs.ts`) : la parité des règles pures, ce
//! qu'en dit `snapshot.test.ts`, et la récupération en deux temps.

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::offline::engine::files::{FileStore, Volume};
use crate::offline::engine::subs::{
    MAX_SUBTITLE_BYTES, OfflineSubtitleSpec, SubtitleSkip, apply_subtitle_response, parse_specs, plan_fetch_all,
    sanitize_tag, subtitle_rel_path,
};
use crate::offline::engine::testing::memory_volume;
use crate::parity;

#[derive(Deserialize)]
struct TagInput {
    tag: String,
}

#[derive(Deserialize)]
struct ListInput {
    json: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PathInput {
    item_id: String,
    spec: OfflineSubtitleSpec,
}

#[test]
fn the_pure_rules_are_those_of_typescript() {
    let tags = parity::load::<TagInput, String>("offline/engine.sanitizeTag.cases.json");
    assert!(tags.len() >= 30, "le jeu de cas communs est trop mince");
    for case in tags {
        assert_eq!(
            sanitize_tag(&case.input.tag),
            case.expected,
            "étiquette — {}",
            case.name
        );
    }
    let lists = parity::load::<ListInput, Vec<OfflineSubtitleSpec>>("offline/engine.parseSpecs.cases.json");
    assert!(lists.len() >= 30, "le jeu de cas communs est trop mince");
    for case in lists {
        assert_eq!(parse_specs(&case.input.json), case.expected, "liste — {}", case.name);
    }
    let paths = parity::load::<PathInput, String>("offline/engine.subtitleRelPath.cases.json");
    assert!(paths.len() >= 40, "le jeu de cas communs est trop mince");
    for case in paths {
        assert_eq!(
            subtitle_rel_path(&case.input.item_id, &case.input.spec),
            case.expected,
            "chemin — {}",
            case.name
        );
    }
}

fn spec(index: f64, format: &str, lang_tag: &str) -> OfflineSubtitleSpec {
    OfflineSubtitleSpec {
        index,
        format: format.to_owned(),
        lang_tag: lang_tag.to_owned(),
    }
}

#[test]
fn the_tag_is_cleaned_before_it_enters_a_file_name() {
    assert_eq!(sanitize_tag("fre-forced"), "fre-forced");
    assert_eq!(sanitize_tag("../evil/FR"), "evilfr");
    assert_eq!(sanitize_tag(""), "und");
    assert!(sanitize_tag(&"x".repeat(100)).len() <= 40);
    // Le chemin d'un side-car reste confiné.
    assert_eq!(
        subtitle_rel_path("i1", &spec(3.0, "srt", "../fre")),
        "media/i1/subs/3-fre.srt"
    );
}

#[test]
fn the_stored_list_tolerates_a_damaged_json() {
    assert_eq!(parse_specs("pas du json"), []);
    assert_eq!(
        parse_specs(r#"[{"index":3,"format":"srt","langTag":"fre"}]"#),
        [spec(3.0, "srt", "fre")]
    );
    // Une entrée incomplète est sautée, pas fatale ; sans étiquette : `und`.
    assert_eq!(
        parse_specs(r#"[{"format":"srt"},{"index":1,"format":"vtt"}]"#),
        [spec(1.0, "vtt", "und")]
    );
}

/// `fetchAll`, rejoué en deux temps : la liste, puis chaque réponse. Rend le
/// nombre de side-cars disponibles, les pistes sautées et les adresses demandées.
fn fetch_all(
    volume: &Volume,
    specs: &[OfflineSubtitleSpec],
    network: &BTreeMap<&str, &[u8]>,
) -> (i64, Vec<(f64, &'static str)>, Vec<String>) {
    let plan = plan_fetch_all("https://tv.exemple", volume, "i1", "ms1", specs);
    let mut skipped: Vec<(f64, &'static str)> = plan
        .skipped
        .iter()
        .map(|skip| (skip.spec.index, skip.reason.as_str()))
        .collect();
    let mut fetched = plan.present;
    let mut asked = Vec::new();
    for request in &plan.requests {
        asked.push(request.url.clone());
        assert_eq!(request.max_bytes, MAX_SUBTITLE_BYTES);
        match apply_subtitle_response(volume, request, network.get(request.url.as_str()).copied()) {
            Ok(()) => fetched += 1,
            Err(reason) => skipped.push((request.spec.index, reason.as_str())),
        }
    }
    (fetched, skipped, asked)
}

const SRT: &str = "https://tv.exemple/api/jellyfin/Videos/i1/ms1/Subtitles/3/Stream.srt";
const VTT: &str = "https://tv.exemple/api/jellyfin/Videos/i1/ms1/Subtitles/5/Stream.vtt";

#[test]
fn each_missing_sidecar_is_asked_to_the_proxy_and_written_beside_the_media() {
    let (files, volume) = memory_volume();
    let specs = [spec(3.0, "srt", "fre"), spec(5.0, "vtt", "ENG-sdh")];
    let network = BTreeMap::from([(SRT, b"1\n00:00".as_slice()), (VTT, b"WEBVTT".as_slice())]);

    let (fetched, skipped, asked) = fetch_all(&volume, &specs, &network);

    assert_eq!((fetched, skipped.len()), (2, 0));
    assert_eq!(asked, [SRT, VTT]);
    assert_eq!(MAX_SUBTITLE_BYTES, 15 * 1024 * 1024);
    assert!(files.has_dir("/racine/media/i1/subs"));
    assert_eq!(
        files.text("/racine/media/i1/subs/3-fre.srt").as_deref(),
        Some("1\n00:00")
    );
    assert_eq!(
        files.text("/racine/media/i1/subs/5-eng-sdh.vtt").as_deref(),
        Some("WEBVTT")
    );

    // Idempotent : un fichier déjà là compte, et plus rien n'est demandé —
    // c'est ce qui permet à la réparation de repasser sans coût.
    let again = plan_fetch_all("https://tv.exemple", &volume, "i1", "ms1", &specs);
    assert_eq!((again.present, again.requests.len(), again.skipped.len()), (2, 0, 0));
}

#[test]
fn a_track_that_cannot_be_a_file_is_skipped_before_any_request() {
    let (_, volume) = memory_volume();
    let specs = [
        spec(3.0, "pgs", "fre"),
        spec(4.0, "SRT", "fre"),
        spec(-1.0, "srt", "fre"),
        spec(5.0, "vtt", "eng"),
    ];
    let plan = plan_fetch_all("https://tv.exemple", &volume, "i1", "ms1", &specs);
    let reasons: Vec<(f64, SubtitleSkip)> = plan.skipped.iter().map(|skip| (skip.spec.index, skip.reason)).collect();
    assert_eq!(
        reasons,
        [
            (3.0, SubtitleSkip::Format),
            (4.0, SubtitleSkip::Format),
            (-1.0, SubtitleSkip::Format)
        ]
    );
    assert_eq!(plan.requests.len(), 1);
    assert_eq!(plan.requests[0].url, VTT);
    assert_eq!(plan.requests[0].target, "/racine/media/i1/subs/5-eng.vtt");

    // Un identifiant de titre qui sortirait de la racine : sauté, jamais demandé.
    for item_id in ["..", "a%2Fb", "a/../../b", "c:"] {
        let plan = plan_fetch_all("https://tv.exemple", &volume, item_id, "ms1", &specs[3..]);
        assert_eq!(
            (plan.requests.len(), plan.skipped[0].reason),
            (0, SubtitleSkip::Path),
            "{item_id}"
        );
    }
    // Aucune piste : rien à faire.
    let empty = plan_fetch_all("https://tv.exemple", &volume, "i1", "ms1", &[]);
    assert_eq!((empty.present, empty.requests.len(), empty.skipped.len()), (0, 0, 0));
}

#[test]
fn a_silent_server_or_a_full_disk_loses_the_track_never_the_media() {
    let (files, volume) = memory_volume();
    let specs = [spec(3.0, "srt", "fre"), spec(5.0, "vtt", "eng")];
    // Délai dépassé, refus du serveur (rien), corps vide : la même piste sautée.
    let network = BTreeMap::from([(VTT, b"".as_slice())]);
    let (fetched, skipped, asked) = fetch_all(&volume, &specs, &network);
    assert_eq!(fetched, 0);
    assert_eq!(skipped, [(3.0, "fetch"), (5.0, "fetch")]);
    assert_eq!(asked.len(), 2);
    assert!(!files.exists("/racine/media/i1/subs/3-fre.srt") && !files.has_dir("/racine/media/i1/subs"));

    // Le disque refuse : la piste est perdue, les autres continuent.
    let network = BTreeMap::from([(SRT, b"srt".as_slice()), (VTT, b"WEBVTT".as_slice())]);
    files.fail_mkdirp.set(true);
    let (fetched, skipped, _) = fetch_all(&volume, &specs, &network);
    assert_eq!((fetched, skipped), (0, vec![(3.0, "write"), (5.0, "write")]));
    // Au passage suivant (la réparation), elles arrivent.
    files.fail_mkdirp.set(false);
    assert_eq!(fetch_all(&volume, &specs, &network).0, 2);
}

#[test]
fn two_tracks_with_the_same_file_name_count_twice_and_write_once() {
    let (files, volume) = memory_volume();
    // Même piste, même étiquette une fois nettoyée : le même fichier.
    let specs = [spec(3.0, "srt", "fre"), spec(3.0, "srt", "F.R.E")];
    let plan = plan_fetch_all("https://tv.exemple", &volume, "i1", "ms1", &specs);
    assert_eq!(plan.requests.len(), 2);
    assert_eq!(plan.requests[0].target, plan.requests[1].target);

    assert_eq!(
        apply_subtitle_response(&volume, &plan.requests[0], Some(b"premier")),
        Ok(())
    );
    // La seconde compte sans réécrire, même si sa propre réponse n'est pas venue.
    assert_eq!(apply_subtitle_response(&volume, &plan.requests[1], None), Ok(()));
    assert_eq!(
        files.text("/racine/media/i1/subs/3-fre.srt").as_deref(),
        Some("premier")
    );
}
