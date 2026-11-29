//! Les adresses du serveur Tentacle (contrat gelé) : parité avec `worker.ts`,
//! et le travail qu'en tire la politique de transfert.

use serde::Deserialize;

use crate::offline::engine::provider::{ServerCreds, ServerPrepare, media_url, prepared_release_url, server_job};
use crate::offline::engine::rows::{OfflineFile, OfflineStatus, OfflineVariant};
use crate::parity;

/// Une ligne de `files` telle que le TypeScript la porte (`FileRow`).
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FileInput {
    id: i64,
    item_id: String,
    media_source_id: String,
    variant: String,
    preset: Option<String>,
    rel_path: String,
    expected_size: Option<i64>,
    audio_stream_index: Option<i64>,
    burn_subtitle_index: Option<i64>,
    source_path: Option<String>,
}

impl FileInput {
    fn row(self) -> OfflineFile {
        OfflineFile {
            id: self.id,
            item_id: self.item_id,
            media_source_id: self.media_source_id,
            variant: OfflineVariant::parse(&self.variant).expect("une variante connue"),
            preset: self.preset,
            rel_path: self.rel_path,
            expected_size: self.expected_size,
            bytes_done: 0,
            status: OfflineStatus::Queued,
            error_code: None,
            audio_stream_index: self.audio_stream_index,
            burn_subtitle_index: self.burn_subtitle_index,
            subtitles_json: None,
            retry_count: 0,
            last_error_at: None,
            next_retry_at: None,
            phase: None,
            subtitles_done: None,
            source_path: self.source_path,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Input {
    server_url: String,
    file: FileInput,
    tag: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Expected {
    url: String,
    release_url: String,
}

#[test]
fn the_media_addresses_are_those_of_typescript() {
    let cases = parity::load::<Input, Expected>("offline/engine.mediaUrl.cases.json");
    assert!(cases.len() >= 30, "le jeu de cas communs est trop mince");
    for case in cases {
        let file = case.input.file.row();
        let prepare = case.input.tag.map(|tag| ServerPrepare { tag });
        assert_eq!(
            media_url(&case.input.server_url, &file, prepare.as_ref()),
            case.expected.url,
            "adresse — {}",
            case.name
        );
        assert_eq!(
            prepared_release_url(&case.input.server_url, &file),
            case.expected.release_url,
            "abandon — {}",
            case.name
        );
    }
}

fn file(variant: OfflineVariant, source_path: Option<&str>) -> OfflineFile {
    FileInput {
        id: 1,
        item_id: "titre".to_owned(),
        media_source_id: "source".to_owned(),
        variant: variant.as_str().to_owned(),
        preset: None,
        rel_path: "media/titre/x".to_owned(),
        expected_size: Some(4_000),
        audio_stream_index: None,
        burn_subtitle_index: None,
        source_path: source_path.map(str::to_owned),
    }
    .row()
}

#[test]
fn the_server_job_resumes_the_original_and_a_held_preparation_only() {
    let creds = ServerCreds {
        server_url: "https://tentacle.test".to_owned(),
        token: "jeton".to_owned(),
    };
    let prepare = ServerPrepare {
        tag: "appareil".to_owned(),
    };
    let original = server_job(&creds, &file(OfflineVariant::Original, None), "/r/a", Some(&prepare));
    assert_eq!((original.resumable, original.release.is_some()), (Some(true), false));
    assert!(!original.url.contains("jeton") && !original.url.contains("prepared"));
    assert_eq!(
        original.headers,
        [("Authorization".to_owned(), "Bearer jeton".to_owned())]
    );

    // Sans la capacité `offline.serverPrepare` : le transcodage tiré en direct, non rejouable.
    let live = server_job(&creds, &file(OfflineVariant::Light, None), "/r/a", None);
    assert_eq!((live.resumable, live.release.is_some()), (Some(false), false));
    assert!(live.url.contains("/api/downloads/light/"));

    // Avec : repris par plage, et la préparation est rendue au serveur à l'arrivée.
    let held = server_job(&creds, &file(OfflineVariant::Light, None), "/r/a", Some(&prepare));
    assert_eq!(held.resumable, Some(true));
    assert!(held.url.contains("/api/downloads/prepared/") && held.url.ends_with("&tag=appareil"));
    let release = held.release.expect("la préparation se rend");
    assert!(!release.url.contains("tag="));

    // Un titre de musique dit lui-même d'où le tirer : jamais la préparation du cœur.
    let music = server_job(
        &creds,
        &file(OfflineVariant::Light, Some("/api/x/offline/1")),
        "/r/a",
        Some(&prepare),
    );
    assert_eq!(music.url, "https://tentacle.test/api/x/offline/1");
    assert_eq!((music.resumable, music.release.is_some()), (Some(false), false));
    assert!(!music.forbidden_is_unavailable);
}
