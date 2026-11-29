//! Le hors ligne en direct : les droits et les paliers contre les règles du
//! serveur (parité), puis l'allégé segment par segment, reprise comprise.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::json;

use super::light::{
    LightSession, light_hls_params, light_request, light_stream_params, parse_light_request, resumes_at_segment,
};
use super::policy::{
    DownloadCapabilities, DownloadPolicySnapshot, KeepKind, capabilities_from_policy, is_library_allowed,
    library_id_from_ancestors, may_keep, normalize_guid, policy_from_user, presets_for,
};
use super::provider::{DirectCreds, original_job, playlist_url};
use super::query::form_query;
use crate::parity;

const ITEM: &str = "0123456789abcdef0123456789abcdef";

fn session() -> LightSession {
    LightSession {
        play_session_id: "0a1b2c3d4e5f60718293a4b5c6d7e8f9".to_owned(),
        device_id: "tentacle-dl-0a1b2c3d".to_owned(),
    }
}

pub fn creds() -> DirectCreds {
    DirectCreds {
        base_url: "https://jellyfin.test".to_owned(),
        authorization: "MediaBrowser Client=\"Tentacle TV\", Token=\"jeton-utilisateur\"".to_owned(),
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LightInput {
    item_id: String,
    query: BTreeMap<String, String>,
}

#[derive(Deserialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
struct LightExpected {
    preset_id: String,
    media_source_id: Option<String>,
    audio_stream_index: Option<i64>,
    burn_subtitle_index: Option<i64>,
    stream_query: String,
}

#[test]
fn the_light_request_and_its_recipe_are_those_of_the_server() {
    let cases = parity::load::<LightInput, Option<LightExpected>>("offline/direct.light.cases.json");
    assert!(cases.len() >= 35, "le jeu de cas communs est trop mince");
    for case in cases {
        let query: Vec<(String, String)> = case.input.query.into_iter().collect();
        let got = parse_light_request(&case.input.item_id, &query).map(|request| LightExpected {
            stream_query: form_query(&light_stream_params(&request, &session())),
            preset_id: request.preset_id,
            media_source_id: request.media_source_id,
            audio_stream_index: request.audio_stream_index,
            burn_subtitle_index: request.burn_subtitle_index,
        });
        assert_eq!(got, case.expected, "{}", case.name);
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PolicyInput {
    policy: Option<DownloadPolicySnapshot>,
    library_id: String,
    guid: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PolicyExpected {
    capabilities: DownloadCapabilities,
    presets: Vec<String>,
    library_allowed: bool,
    normalized_guid: String,
}

#[test]
fn the_rights_are_those_the_server_applies() {
    let cases = parity::load::<PolicyInput, PolicyExpected>("offline/direct.policy.cases.json");
    assert_eq!(
        cases.len(),
        65,
        "les 64 combinaisons de droits, et la politique illisible"
    );
    for case in cases {
        let policy = case.input.policy.as_ref();
        let capabilities = capabilities_from_policy(policy);
        assert_eq!(capabilities, case.expected.capabilities, "droits — {}", case.name);
        assert_eq!(
            presets_for(&capabilities),
            case.expected.presets,
            "paliers — {}",
            case.name
        );
        let allowed = policy.is_some_and(|policy| is_library_allowed(policy, &case.input.library_id));
        assert_eq!(allowed, case.expected.library_allowed, "bibliothèque — {}", case.name);
        assert_eq!(
            normalize_guid(&case.input.guid),
            case.expected.normalized_guid,
            "{}",
            case.name
        );
    }
}

#[test]
fn the_policy_is_read_from_users_me_and_an_unreadable_answer_grants_nothing() {
    // La forme de `GET /Users/Me` (Jellyfin 10.11), réduite à ce qu'on en lit.
    let user = json!({
        "Name": "compte", "Id": "0000",
        "Policy": {
            "IsAdministrator": false, "EnableContentDownloading": true, "EnableMediaConversion": false,
            "EnableVideoPlaybackTranscoding": true, "EnableAudioPlaybackTranscoding": true,
            "EnablePlaybackRemuxing": true, "EnableAllFolders": false,
            "EnabledFolders": ["AAAAAAAA-0000-0000-0000-000000000001", 7],
            "BlockedMediaFolders": ["bbbbbbbb000000000000000000000002"],
        },
    });
    let policy = policy_from_user(&user);
    assert!(policy.enable_content_downloading && !policy.enable_media_conversion);
    assert_eq!(policy.enabled_folders, ["aaaaaaaa000000000000000000000001"]);
    let capabilities = capabilities_from_policy(Some(&policy));
    // Sans le droit de conversion : l'original et le remux, jamais un palier qui recompresse.
    assert_eq!(presets_for(&capabilities), ["pmax"]);
    let library = Some("aaaaaaaa000000000000000000000001");
    assert!(may_keep(Some(&policy), library, KeepKind::Original));
    assert!(may_keep(Some(&policy), library, KeepKind::Remux));
    assert!(!may_keep(Some(&policy), library, KeepKind::Light));
    // Bibliothèque bloquée, inconnue, ou politique illisible : on ferme.
    assert!(!may_keep(
        Some(&policy),
        Some("bbbbbbbb000000000000000000000002"),
        KeepKind::Original
    ));
    assert!(!may_keep(Some(&policy), None, KeepKind::Original));
    assert!(!may_keep(None, library, KeepKind::Original));
    for unreadable in [
        json!(null),
        json!({}),
        json!({ "Policy": "x" }),
        json!({ "Policy": { "EnableContentDownloading": "true" } }),
    ] {
        assert_eq!(
            capabilities_from_policy(Some(&policy_from_user(&unreadable))),
            DownloadCapabilities::default()
        );
    }
}

#[test]
fn the_library_of_a_title_is_its_last_collection_folder() {
    let ancestors = json!([
        { "Id": "11111111-0000-0000-0000-000000000000", "Type": "Season" },
        { "Id": "22222222-0000-0000-0000-000000000000", "Type": "Series" },
        { "Id": "AAAAAAAA-0000-0000-0000-000000000001", "Type": "CollectionFolder" },
        { "Id": "ffffffff-0000-0000-0000-000000000000", "Type": "AggregateFolder" },
    ]);
    assert_eq!(
        library_id_from_ancestors(&ancestors).as_deref(),
        Some("aaaaaaaa000000000000000000000001")
    );
    // Aucun dossier de collection : le dernier ancêtre.
    let plain = json!([{ "Id": "11111111-0000-0000-0000-000000000000", "Type": "Folder" }, { "Id": "22-22", "Type": "Folder" }]);
    assert_eq!(library_id_from_ancestors(&plain).as_deref(), Some("2222"));
    for nothing in [
        json!([]),
        json!(null),
        json!({ "Id": "x" }),
        json!([{ "Type": "Folder" }]),
    ] {
        assert_eq!(library_id_from_ancestors(&nothing), None);
    }
}

#[test]
fn the_original_comes_from_jellyfin_download_by_range_with_the_user_token_in_a_header() {
    let job = original_job(&creds(), ITEM, "/racine/media/film/original.mkv", Some(4_000));
    assert_eq!(job.url, format!("https://jellyfin.test/Items/{ITEM}/Download"));
    // Le jeton ne va jamais dans l'adresse.
    assert!(!job.url.contains("jeton") && !job.url.contains("api_key"));
    assert_eq!(job.headers.len(), 1);
    assert_eq!(job.headers[0].0, "Authorization");
    assert_eq!(job.resumable, None);
    assert!(job.release.is_none() && job.forbidden_is_unavailable);
}

#[test]
fn the_direct_light_recipe_is_the_server_recipe_in_fmp4_segments() {
    let request = light_request(ITEM, Some("p720"), None, Some(1), Some(3)).expect("une demande valide");
    let hls = light_hls_params(&request, &session());
    let progressive = light_stream_params(&request, &session());
    // Mêmes paliers, mêmes pistes, même session : seules la tête et la copie de l'image changent.
    for key in [
        "videoCodec",
        "audioCodec",
        "videoBitRate",
        "audioBitRate",
        "maxHeight",
        "audioStreamIndex",
        "subtitleStreamIndex",
        "subtitleMethod",
        "deviceId",
        "playSessionId",
        "allowAudioStreamCopy",
    ] {
        assert_eq!(hls.get(key), progressive.get(key), "{key}");
    }
    assert_eq!(hls.get("segmentContainer"), Some("mp4"));
    // Mesuré : en HLS, la hauteur SEULE est ignorée. La largeur l'accompagne (16:9, paire).
    assert_eq!((hls.get("maxWidth"), hls.get("maxHeight")), (Some("1280"), Some("720")));
    let small = light_request(ITEM, Some("p480"), None, None, None).expect("une demande valide");
    assert_eq!(light_hls_params(&small, &session()).get("maxWidth"), Some("854"));
    assert!(!hls.contains("static") && !hls.contains("container") && !hls.contains("context"));
    // La reprise au segment exige une image réencodée ; le remux la recopie et repart de zéro.
    assert!(resumes_at_segment(&request));
    assert_eq!(hls.get("allowVideoStreamCopy"), Some("false"));
    let remux = light_request(ITEM, Some("pmax"), None, None, None).expect("une demande valide");
    assert!(!resumes_at_segment(&remux));
    let remux_params = light_hls_params(&remux, &session());
    assert_eq!(remux_params.get("allowVideoStreamCopy"), Some("true"));
    assert!(
        !remux_params.contains("maxWidth"),
        "le remux ne borne aucune définition"
    );
    let url = playlist_url(&creds(), &request, &session());
    assert!(url.starts_with(&format!(
        "https://jellyfin.test/Videos/{ITEM}/main.m3u8?segmentContainer=mp4&videoCodec=h264&"
    )));
    assert!(!url.contains("jeton"));
}
