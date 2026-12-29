//! L'orchestrateur et l'ALLÉGÉ : la préparation tenue par le serveur
//! (`serverPrepare.test.ts`), et l'allégé pris en direct de Jellyfin, de la
//! liste des segments au fichier assemblé — reprise au segment comprise.

use super::engine_bench::{ITEM, bench, calls, cut, direct, finalize_requests, playlist, transfer, transfers};
use crate::offline::direct::segments::work_dir;
use crate::offline::engine::attempt::HostOutcome;
use crate::offline::engine::attempt_playlist::PlaylistAnswer;
use crate::offline::engine::end::FinalizeVerdict;
use crate::offline::engine::engine_types::{EngineLimits, EngineOutput};
use crate::offline::engine::files::FileStore;
use crate::offline::engine::light_index::remuxed_path;
use crate::offline::engine::light_index::tests::{fragmented, whole};
use crate::offline::engine::rows::{OfflineStatus, OfflineVariant};
use crate::offline::engine::testing::recorded;

const LIGHT: &str = "/racine/media/0123456789abcdef0123456789abcdef/light.mp4";
const PLAYLIST: &str = "#EXTM3U\n#EXT-X-PLAYLIST-TYPE:VOD\n#EXT-X-MAP:URI=\"hls1/main/-1.mp4?v=1\"\n#EXTINF:6.0, nodesc\nhls1/main/0.mp4?v=1\n#EXTINF:6.0, nodesc\nhls1/main/1.mp4?v=1\n#EXT-X-ENDLIST\n";

/// Démarre un allégé en direct et rend l'adresse de sa liste.
fn start_direct_light(bench: &mut super::engine_bench::Bench, preset: &str) -> (i64, String) {
    let file = bench.add(ITEM, OfflineVariant::Light, 1);
    bench
        .engine
        .db()
        .execute(
            "UPDATE files SET preset = ? WHERE id = ?",
            rusqlite::params![preset, file],
        )
        .expect("le palier");
    let started = bench.engine.start(direct(), 10).expect("démarrage");
    assert!(transfers(&started).is_empty(), "rien ne part avant la liste");
    let (file_id, url) = playlist(&started).expect("la liste est demandée");
    assert_eq!(file_id, file);
    (file, url)
}

#[test]
fn a_direct_light_file_goes_from_the_playlist_to_the_assembled_file_then_to_the_platform_remux() {
    let mut bench = bench();
    bench
        .engine
        .set_limits(
            EngineLimits {
                finalizes_light: true,
                ..EngineLimits::default()
            },
            0,
        )
        .expect("réglage");
    let (file, url) = start_direct_light(&mut bench, "p720");
    assert!(url.starts_with(&format!(
        "https://jellyfin.test/Videos/{ITEM}/main.m3u8?segmentContainer=mp4&"
    )));
    assert!(url.contains("allowVideoStreamCopy=false") && !url.contains("jeton"));
    let answered = bench
        .engine
        .on_playlist(file, &url, PlaylistAnswer::Body(PLAYLIST.to_owned()), 20)
        .expect("la liste");
    // Les pièces partent une à une, dans l'ordre : initialisation, puis segments.
    let (_, init) = transfer(&answered);
    assert!(init.url.ends_with("/hls1/main/-1.mp4?v=1") && init.part_path.ends_with("init.mp4.part"));
    let start = fragmented();
    let after_init = bench.deliver(file, &init, &start, 30);
    assert!(
        calls(&after_init).is_empty(),
        "le transcodage ne s'arrête pas entre deux pièces"
    );
    let (_, first) = transfer(&after_init);
    assert!(first.url.ends_with("/hls1/main/0.mp4?v=1"));
    let after_first = bench.deliver(file, &first, b"[seg0]", 40);
    let received = i64::try_from(start.len() + 6).expect("petit");
    assert_eq!(
        bench.row(file).bytes_done,
        received,
        "la progression est celle du FICHIER"
    );
    let (_, second) = transfer(&after_first);
    let finished = bench.deliver(file, &second, b"[seg1]", 50);
    // Tout est là : assemblé, le transcodage arrêté, puis remis au remux natif.
    let whole_film = [start.as_slice(), b"[seg0][seg1]"].concat();
    assert_eq!(bench.files.read_bytes(LIGHT).as_deref(), Ok(whole_film.as_slice()));
    assert!(bench.files.list_files(&work_dir(LIGHT)).is_empty());
    let stops = calls(&finished);
    assert_eq!(stops.len(), 1);
    assert!(
        stops[0]
            .url
            .starts_with("https://jellyfin.test/Videos/ActiveEncodings?deviceId=tentacle-dl-")
    );
    assert_eq!(stops[0].headers[0].0, "Authorization");
    assert_eq!(finalize_requests(&finished), [file]);
    let remuxed = whole(true);
    (bench.files.write_bytes(&remuxed_path(LIGHT), &remuxed)).expect("le remux");
    bench
        .engine
        .on_finalized(file, FinalizeVerdict::Ok, 60)
        .expect("finalisation");
    let row = bench.row(file);
    assert_eq!(
        (row.status, row.bytes_done, row.phase),
        (
            OfflineStatus::Complete,
            i64::try_from(remuxed.len()).expect("petit"),
            None
        )
    );
}

/// Un allégé en direct coupé au milieu de son second segment (rang 1, que
/// la liste dit commencer à 6,0 s), puis relancé à l'échéance. Les pièces
/// sont de VRAIS octets de Jellyfin : le raccord se lit dedans.
fn cut_then_resume(bench: &mut super::engine_bench::Bench) -> (i64, crate::offline::engine::transfer::DriverRequest) {
    let (file, url) = start_direct_light(bench, "p720");
    let answered = bench
        .engine
        .on_playlist(file, &url, PlaylistAnswer::Body(PLAYLIST.to_owned()), 20);
    let (_, init) = transfer(&answered.expect("la liste"));
    let (_, first) = transfer(&bench.deliver(file, &init, &recorded("init.mp4.bin"), 30));
    let (_, second) = transfer(&bench.deliver(file, &first, b"[seg0]", 40));
    bench.write(&second, b"[se");
    let cut_out = bench.outcome(file, cut(3), 1_000);
    let paused = bench.row(file);
    assert_eq!(
        (paused.status, paused.next_retry_at),
        (OfflineStatus::Paused, Some(6_000))
    );
    // Seules les pièces entières comptent ; et la coupure n'arrête PAS le
    // transcodage : tant qu'il vit, le segment suivant sera à l'heure.
    assert_eq!(paused.bytes_done, 1_366 + 6);
    assert!(calls(&cut_out).is_empty());
    // À l'échéance : la pièce qui manquait, et elle seule — ni la liste, ni les pièces déjà entières.
    let resumed = bench.engine.sweep_retries(6_000).expect("balayage");
    assert!(playlist(&resumed).is_none());
    let (_, again) = transfer(&resumed);
    assert_eq!((again.url.as_str(), again.resume_from), (second.url.as_str(), 0));
    (file, again)
}

#[test]
fn a_cut_direct_light_file_resumes_at_the_segment_when_the_same_transcode_still_runs() {
    let mut bench = bench();
    let (file, again) = cut_then_resume(&mut bench);
    // Le même transcodage vit encore chez Jellyfin : son segment commence à 6,0 s, à l'heure.
    let on_time = recorded("segment-2-first-run.head.bin");
    let finished = bench.deliver(file, &again, &on_time, 6_100);
    assert!(playlist(&finished).is_none());
    assert_eq!(bench.row(file).status, OfflineStatus::Complete);
    let assembled = bench.files.read_bytes(LIGHT).expect("le fichier assemblé");
    assert_eq!(assembled.len(), 1_366 + 6 + on_time.len());
    assert!(assembled.ends_with(&on_time));
}

#[test]
fn a_restarted_transcode_that_does_not_line_up_restarts_the_file_from_zero() {
    let mut bench = bench();
    let (file, again) = cut_then_resume(&mut bench);
    // Jellyfin a relancé ffmpeg : son segment commence à 8,0 s au lieu de 6,0 (mesuré, 10.11.11).
    // Assemblé tel quel, le fichier porterait des images en double.
    let early = recorded("segment-3-restarted.head.bin");
    let restarted = bench.deliver(file, &again, &early, 6_100);
    assert!(transfers(&restarted).is_empty());
    assert_eq!(calls(&restarted).len(), 1, "l'ancien transcodage est arrêté");
    let (_, fresh) = playlist(&restarted).expect("une liste neuve est demandée");
    assert!(fresh.contains("/main.m3u8?"));
    assert!(bench.files.list_files(&work_dir(LIGHT)).is_empty());
    let row = bench.row(file);
    assert_eq!((row.status, row.bytes_done), (OfflineStatus::Downloading, 0));
    // La nouvelle liste arrive : tout repart du segment d'initialisation.
    let answered = bench
        .engine
        .on_playlist(file, &fresh, PlaylistAnswer::Body(PLAYLIST.to_owned()), 6_200);
    let (_, init) = transfer(&answered.expect("la liste"));
    assert!(init.part_path.ends_with("init.mp4.part"));
}

#[test]
fn a_direct_remux_restarts_from_zero_after_a_cut() {
    let mut bench = bench();
    let (file, url) = start_direct_light(&mut bench, "pmax");
    assert!(url.contains("allowVideoStreamCopy=true") && url.contains("videoCodec=h264%2Chevc"));
    let (_, init) = transfer(
        &bench
            .engine
            .on_playlist(file, &url, PlaylistAnswer::Body(PLAYLIST.to_owned()), 20)
            .expect("la liste"),
    );
    let (_, first) = transfer(&bench.deliver(file, &init, b"[init]", 30));
    bench.write(&first, b"[se");
    bench.outcome(file, cut(3), 1_000);
    // L'image copiée ne se raccorde pas au segment : on redemande la liste, et tout repart.
    let resumed = bench.engine.sweep_retries(6_000).expect("balayage");
    assert!(playlist(&resumed).is_some() && transfers(&resumed).is_empty());
    assert!(bench.files.list_files(&work_dir(LIGHT)).is_empty());
}

#[test]
fn pausing_or_canceling_a_direct_light_file_stops_the_transcode_and_only_a_cancel_drops_the_pieces() {
    let mut bench = bench();
    let (file, url) = start_direct_light(&mut bench, "p720");
    let (_, init) = transfer(
        &bench
            .engine
            .on_playlist(file, &url, PlaylistAnswer::Body(PLAYLIST.to_owned()), 20)
            .expect("la liste"),
    );
    let (_, first) = transfer(&bench.deliver(file, &init, b"[init]", 30));
    bench.engine.pause(file, 35).expect("pause");
    let paused = bench.outcome(file, HostOutcome::Paused { bytes_known: 0 }, 40);
    assert_eq!(calls(&paused).len(), 1);
    assert_eq!(
        (bench.row(file).status, bench.row(file).bytes_done),
        (OfflineStatus::Paused, 6)
    );
    assert!(
        !bench.files.list_files(&work_dir(LIGHT)).is_empty(),
        "la pause garde les pièces"
    );
    // Reprise : la pièce en cours, pas la liste.
    let (_, again) = transfer(&bench.engine.resume(file, 50).expect("reprise"));
    assert_eq!(again.url, first.url);
    // Annulé en vol : le transcodage est arrêté et les pièces partent.
    bench.engine.cancel(file, 55).expect("annulation");
    let canceled = bench.outcome(file, HostOutcome::Canceled, 60);
    assert_eq!(calls(&canceled).len(), 1);
    assert_eq!(bench.row(file).status, OfflineStatus::Canceled);
    assert!(bench.files.list_files(&work_dir(LIGHT)).is_empty());
}

#[test]
fn a_playlist_that_does_not_come_ends_the_attempt_with_the_right_code() {
    let cases = [
        (PlaylistAnswer::Unreachable, OfflineStatus::Paused, None),
        (PlaylistAnswer::Status(500), OfflineStatus::Paused, None),
        (PlaylistAnswer::Status(403), OfflineStatus::Error, Some("unavailable")),
        (PlaylistAnswer::Status(404), OfflineStatus::Error, Some("unavailable")),
        // Un portail captif répond du HTML : une coupure, pas un défaut du titre.
        (PlaylistAnswer::Body("<html>".to_owned()), OfflineStatus::Paused, None),
        (
            PlaylistAnswer::Body("#EXTM3U\n#EXTINF:6.0,\nhls1/main/0.mp4\n".to_owned()),
            OfflineStatus::Error,
            Some("unexpected"),
        ),
    ];
    for (answer, status, code) in cases {
        let mut bench = bench();
        let (file, url) = start_direct_light(&mut bench, "p720");
        let out = bench
            .engine
            .on_playlist(file, &url, answer.clone(), 20)
            .expect("la réponse");
        let row = bench.row(file);
        assert_eq!((row.status, row.error_code.as_deref()), (status, code), "{answer:?}");
        assert!(out.contains(&EngineOutput::Busy(false)), "{answer:?}");
    }
    // Un geste pendant la demande l'emporte sur la réponse.
    let mut bench = super::engine_bench::bench();
    let (file, url) = start_direct_light(&mut bench, "p720");
    bench.engine.cancel(file, 15).expect("annulation");
    let out = bench
        .engine
        .on_playlist(file, &url, PlaylistAnswer::Body(PLAYLIST.to_owned()), 20)
        .expect("la réponse");
    assert!(transfers(&out).is_empty());
    assert_eq!(bench.row(file).status, OfflineStatus::Canceled);
}
