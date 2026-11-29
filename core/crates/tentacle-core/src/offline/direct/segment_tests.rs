//! L'allégé en direct, de bout en bout sur un disque en mémoire : chaque
//! pièce passe par la politique de transfert (comme un fichier), une coupure
//! reprend AU SEGMENT, le remux repart de zéro, l'assemblage se rejoue.

use super::hls::parse_media_playlist;
use super::policy::{capabilities_from_policy, library_id_from_ancestors, policy_from_user, presets_for};
use super::provider::piece_job;
use super::segments::starts_on_time;
use super::segments::{
    LightPlan, LightStep, Piece, assemble, bytes_received, load_plan, next_step, piece_path, resume_plan, save_plan,
    work_dir,
};
use super::tests::creds;
use crate::offline::engine::files::FileStore;
use crate::offline::engine::testing::{MemoryFiles, memory_volume, recorded};
use crate::offline::engine::transfer::{
    DriverFailure, DriverOutcome, FailureCode, TransferEnd, TransferFlags, TransferStart, start_transfer,
};

const FINAL: &str = "/racine/media/film/light.mp4";
const PLAYLIST_URL: &str = "https://jellyfin.test/Videos/film/main.m3u8?segmentContainer=mp4&videoCodec=h264";
const PLAYLIST: &str = "#EXTM3U\n#EXT-X-PLAYLIST-TYPE:VOD\n#EXT-X-MAP:URI=\"hls1/main/-1.mp4?v=1\"\n#EXTINF:6.0, nodesc\nhls1/main/0.mp4?v=1\n#EXTINF:6.0, nodesc\nhls1/main/1.mp4?v=1\n#EXTINF:2.5, nodesc\nhls1/main/2.mp4?v=1\n#EXT-X-ENDLIST\n";

fn plan(resumes_at_segment: bool) -> LightPlan {
    let playlist = parse_media_playlist(PLAYLIST).expect("une liste complète");
    LightPlan::new(
        PLAYLIST_URL,
        playlist,
        resumes_at_segment,
        "session",
        "tentacle-dl-0000aaaa",
    )
}

/// Tire une pièce : la politique décide, le « pilote » écrit `body` dans le
/// `.part` (ou échoue), la politique conclut.
fn fetch(files: &MemoryFiles, plan: &LightPlan, piece: Piece, body: Option<&[u8]>) -> TransferEnd {
    let url = plan.url(piece).expect("la pièce a une adresse");
    let target = piece_path(files, FINAL, piece);
    let job = piece_job(&creds(), &url, &target);
    let TransferStart::Started(run, request) = start_transfer(files, job, 0) else {
        panic!("la pièce aurait dû partir");
    };
    assert_eq!(request.url, url);
    // Une pièce repart toujours de zéro, et n'arrête jamais le transcodage.
    assert_eq!(request.resume_from, 0);
    let outcome = match body {
        Some(body) => {
            files.write_bytes(&request.part_path, body).expect("le pilote écrit");
            DriverOutcome::Done {
                status: 200,
                retry_after_ms: None,
            }
        }
        None => {
            files
                .write_bytes(&request.part_path, b"moit")
                .expect("le pilote écrit un début");
            DriverOutcome::Failed {
                cause: DriverFailure::Network,
                bytes_known: 4,
            }
        }
    };
    let conclusion = run.conclude(files, outcome, TransferFlags::default());
    assert!(
        conclusion.calls.is_empty(),
        "aucun arrêt de transcodage entre deux pièces"
    );
    conclusion.end
}

#[test]
fn every_piece_address_resolves_against_the_playlist() {
    let plan = plan(true);
    assert_eq!(
        plan.url(Piece::Init).as_deref(),
        Some("https://jellyfin.test/Videos/film/hls1/main/-1.mp4?v=1")
    );
    assert_eq!(
        plan.url(Piece::Segment(2)).as_deref(),
        Some("https://jellyfin.test/Videos/film/hls1/main/2.mp4?v=1")
    );
    assert_eq!(plan.url(Piece::Segment(3)), None);
}

#[test]
fn a_light_file_is_taken_piece_by_piece_then_assembled_in_order() {
    let (files, _) = memory_volume();
    assert_eq!(next_step(files.as_ref(), FINAL, None), LightStep::Plan);
    let plan = plan(true);
    save_plan(files.as_ref(), FINAL, &plan).expect("le plan s'écrit");
    let bodies: [(Piece, &[u8]); 4] = [
        (Piece::Init, b"[init]"),
        (Piece::Segment(0), b"[seg0]"),
        (Piece::Segment(1), b"[seg1]"),
        (Piece::Segment(2), b"[s2]"),
    ];
    for (piece, body) in bodies {
        assert_eq!(next_step(files.as_ref(), FINAL, Some(&plan)), LightStep::Fetch(piece));
        let end = fetch(files.as_ref(), &plan, piece, Some(body));
        assert_eq!(
            end,
            TransferEnd::Complete {
                final_size: i64::try_from(body.len()).expect("petit")
            }
        );
    }
    assert_eq!(next_step(files.as_ref(), FINAL, Some(&plan)), LightStep::Assemble);
    assert_eq!(bytes_received(files.as_ref(), FINAL), 22);
    assert_eq!(assemble(files.as_ref(), FINAL, &plan).ok(), Some(22));
    assert_eq!(files.text(FINAL).as_deref(), Some("[init][seg0][seg1][s2]"));
    // Le dossier de travail part avec l'assemblage, le `.part` aussi.
    assert!(files.list_files(&work_dir(FINAL)).is_empty());
    assert!(!files.exists(&format!("{FINAL}.part")));
}

#[test]
fn a_cut_resumes_at_the_first_missing_segment_not_from_zero() {
    let (files, _) = memory_volume();
    let plan = plan(true);
    save_plan(files.as_ref(), FINAL, &plan).expect("le plan s'écrit");
    fetch(files.as_ref(), &plan, Piece::Init, Some(b"[init]"));
    fetch(files.as_ref(), &plan, Piece::Segment(0), Some(b"[seg0]"));
    // Le flux est coupé au milieu du segment 1 : une pause système, comme tout transfert.
    let cut = fetch(files.as_ref(), &plan, Piece::Segment(1), None);
    assert_eq!(cut, TransferEnd::failed(FailureCode::Network, 4));
    // Seules les pièces ENTIÈRES comptent : le segment 1 n'existe pas sous son nom.
    assert_eq!(bytes_received(files.as_ref(), FINAL), 12);

    // L'application redémarre : le plan est relu du disque, rien n'est redemandé à Jellyfin.
    let resumed = resume_plan(files.as_ref(), FINAL).expect("le plan se reprend");
    assert_eq!(resumed, plan);
    assert_eq!(
        next_step(files.as_ref(), FINAL, Some(&resumed)),
        LightStep::Fetch(Piece::Segment(1))
    );
    fetch(files.as_ref(), &resumed, Piece::Segment(1), Some(b"[seg1]"));
    fetch(files.as_ref(), &resumed, Piece::Segment(2), Some(b"[s2]"));
    assert_eq!(assemble(files.as_ref(), FINAL, &resumed).ok(), Some(22));
    assert_eq!(files.text(FINAL).as_deref(), Some("[init][seg0][seg1][s2]"));
}

#[test]
fn a_remux_does_not_resume_at_a_segment_it_restarts_from_zero() {
    // L'image COPIÉE se coupe sur les images clés de la source : le raccord
    // d'un ffmpeg relancé porterait des images en double.
    let (files, _) = memory_volume();
    let plan = plan(false);
    save_plan(files.as_ref(), FINAL, &plan).expect("le plan s'écrit");
    fetch(files.as_ref(), &plan, Piece::Init, Some(b"[init]"));
    fetch(files.as_ref(), &plan, Piece::Segment(0), Some(b"[seg0]"));
    assert_eq!(resume_plan(files.as_ref(), FINAL), None);
    assert_eq!(bytes_received(files.as_ref(), FINAL), 0);
    assert_eq!(next_step(files.as_ref(), FINAL, None), LightStep::Plan);
}

#[test]
fn an_interrupted_assembly_replays_without_asking_anything_again() {
    let (files, _) = memory_volume();
    let plan = plan(true);
    save_plan(files.as_ref(), FINAL, &plan).expect("le plan s'écrit");
    for (piece, body) in [
        (Piece::Init, "i"),
        (Piece::Segment(0), "a"),
        (Piece::Segment(1), "b"),
        (Piece::Segment(2), "c"),
    ] {
        fetch(files.as_ref(), &plan, piece, Some(body.as_bytes()));
    }
    files.fail_rename.set(true);
    assert!(assemble(files.as_ref(), FINAL, &plan).is_err());
    // Les pièces sont toujours là : on rejoue, sans doubler ce qui était déjà écrit.
    assert_eq!(next_step(files.as_ref(), FINAL, Some(&plan)), LightStep::Assemble);
    files.fail_rename.set(false);
    assert_eq!(assemble(files.as_ref(), FINAL, &plan).ok(), Some(4));
    assert_eq!(files.text(FINAL).as_deref(), Some("iabc"));
}

#[test]
fn an_unreadable_or_empty_plan_is_no_plan() {
    let (files, _) = memory_volume();
    files
        .write_bytes(&format!("{}/plan.json", work_dir(FINAL)), b"{pas du json")
        .expect("un plan abîmé");
    assert_eq!(load_plan(files.as_ref(), FINAL), None);
    let mut empty = plan(true);
    empty.segments.clear();
    save_plan(files.as_ref(), FINAL, &empty).expect("le plan s'écrit");
    assert_eq!(load_plan(files.as_ref(), FINAL), None);
    // Une pièce vide ne compte pas comme reçue.
    let plan = plan(true);
    save_plan(files.as_ref(), FINAL, &plan).expect("le plan s'écrit");
    files
        .write_bytes(&piece_path(files.as_ref(), FINAL, Piece::Init), b"")
        .expect("une pièce vide");
    assert_eq!(
        next_step(files.as_ref(), FINAL, Some(&plan)),
        LightStep::Fetch(Piece::Init)
    );
}

/// Les réponses d'un VRAI Jellyfin 10.11.11 (`core/contract/jellyfin/offline/`).
mod recorded_answers {
    use super::*;

    #[test]
    fn the_real_playlist_lists_every_segment_up_front() {
        let text = String::from_utf8(recorded("main.m3u8")).expect("du texte");
        let playlist = parse_media_playlist(&text).expect("une liste complète");
        // Un titre de 60 s, en segments de 3 s : 20 segments et une queue.
        assert_eq!(playlist.segments.len(), 21);
        assert!(playlist.segments[..20].iter().all(|segment| segment.duration_s == 3.0));
        assert_eq!(playlist.segments[20].duration_s, 0.021);
        assert!(
            playlist
                .init_uri
                .as_deref()
                .is_some_and(|uri| uri.starts_with("hls1/main/-1.mp4?"))
        );
        assert!(playlist.segments[7].uri.starts_with("hls1/main/7.mp4?"));
        // Jellyfin recopie la requête dans chaque adresse : la session y est, jamais un jeton.
        assert!(playlist.segments[0].uri.contains("playSessionId=") && !playlist.segments[0].uri.contains("api_key"));
    }

    #[test]
    fn a_resumed_segment_is_kept_only_if_it_starts_when_the_playlist_says() {
        let (files, _) = memory_volume();
        let text = String::from_utf8(recorded("main.m3u8")).expect("du texte");
        let playlist = parse_media_playlist(&text).expect("une liste complète");
        let plan = LightPlan::new(PLAYLIST_URL, playlist, true, "session", "tentacle-dl-0000aaaa");
        files
            .write_bytes(
                &piece_path(files.as_ref(), FINAL, Piece::Init),
                &recorded("init.mp4.bin"),
            )
            .expect("init");
        // Segment 2 du premier transcodage : 6,0 s, comme le dit la liste.
        files
            .write_bytes(
                &piece_path(files.as_ref(), FINAL, Piece::Segment(2)),
                &recorded("segment-2-first-run.head.bin"),
            )
            .expect("segment");
        assert!(starts_on_time(files.as_ref(), FINAL, &plan, 2));
        // Segment 3 d'un transcodage RELANCÉ : 8,0 s là où la liste dit 9,0.
        files
            .write_bytes(
                &piece_path(files.as_ref(), FINAL, Piece::Segment(3)),
                &recorded("segment-3-restarted.head.bin"),
            )
            .expect("segment");
        assert!(!starts_on_time(files.as_ref(), FINAL, &plan, 3));
        // Illisible ou absent : on ne suppose rien.
        files
            .write_bytes(&piece_path(files.as_ref(), FINAL, Piece::Segment(4)), b"pas un segment")
            .expect("segment");
        assert!(!starts_on_time(files.as_ref(), FINAL, &plan, 4));
        assert!(!starts_on_time(files.as_ref(), FINAL, &plan, 5));
    }

    #[test]
    fn the_real_account_policy_and_ancestors_give_the_rights_and_the_library() {
        let user: serde_json::Value = serde_json::from_slice(&recorded("users-me.json")).expect("du JSON");
        let policy = policy_from_user(&user);
        assert!(policy.enable_content_downloading && policy.enable_media_conversion && policy.enable_all_folders);
        let capabilities = capabilities_from_policy(Some(&policy));
        assert_eq!(presets_for(&capabilities), ["p1080", "p720", "p480", "pmax"]);
        // La bibliothèque est le DERNIER dossier de collection — un `UserRootFolder` le suit.
        let ancestors: serde_json::Value = serde_json::from_slice(&recorded("ancestors.json")).expect("du JSON");
        assert_eq!(
            library_id_from_ancestors(&ancestors).as_deref(),
            Some("aaaaaaaa000000000000000000000001")
        );
    }
}
