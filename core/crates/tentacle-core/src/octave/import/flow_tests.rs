//! Le déroulé d'un import par le cœur : les étapes, l'avancée, le bilan et ses motifs, les refus.

use serde_json::json;

use super::*;

#[test]
fn the_steps_and_the_progress() {
    let reading = view_of(
        &json!({ "jobId": "j", "stage": "reading", "source": null, "name": null, "total": 0, "matched": 0, "found": 0 }),
    );
    assert_eq!((reading.phase.as_str(), reading.fraction), ("reading", 0.06));
    let matching = view_of(
        &json!({ "stage": "matching", "source": "deezer", "name": "Soirée", "total": 40, "matched": 20, "found": 12 }),
    );
    assert_eq!(matching.phase, "matching");
    assert!((matching.fraction - 0.5).abs() < 1e-9, "{}", matching.fraction);
    assert_eq!((matching.name.as_deref(), matching.found), (Some("Soirée"), 12));
    assert_eq!(fraction_of("creating", 0, 0), 0.95);
}

#[test]
fn a_done_job_tells_its_report() {
    let absent: Vec<_> = (0..8)
        .map(|index| {
            json!({ "index": 10 - index, "title": format!("T{index}"), "artists": ["A"], "position": 0,
            "sourceBlocked": if index == 0 { json!("region") } else { json!(null) } })
        })
        .collect();
    let view = view_of(&json!({ "stage": "done", "total": 20, "matched": 20, "found": 12,
        "result": { "playlistId": "pl", "name": "Soirée", "source": "spotify", "total": 20, "added": 12, "absent": absent, "truncated": false } }));
    assert_eq!(
        (view.phase.as_str(), view.fraction, view.failure.as_deref()),
        ("done", 1.0, None)
    );
    let report = view.report.expect("un bilan");
    assert_eq!(
        (report.kept, report.total, report.folded, report.unlisted),
        (12, 20, true, 0)
    );
    // Dans l'ordre de la source ; le motif de la source d'abord, sinon « aucune extension ».
    assert_eq!(report.listed.first().map(|t| t.index), Some(3));
    assert_eq!(
        report.listed.last().map(|t| (t.index, t.reason.as_str())),
        Some((10, "region"))
    );
    assert_eq!(
        report
            .reasons
            .iter()
            .map(|r| (r.reason.as_str(), r.count))
            .collect::<Vec<_>>(),
        [("region", 1), ("noExtension", 7)]
    );
}

#[test]
fn a_failed_job_says_why() {
    let view = view_of(&json!({ "stage": "failed", "failure": "private", "total": 0, "matched": 0, "found": 0 }));
    assert_eq!(
        (view.phase.as_str(), view.failure.as_deref()),
        ("failed", Some("private"))
    );
    // « Fini » sans résultat : un échec, jamais un bilan vide.
    let view = view_of(&json!({ "stage": "done" }));
    assert_eq!(view.failure.as_deref(), Some("failed"));
}

#[test]
fn what_the_core_does_not_read_is_said_before_sending() {
    assert_eq!(
        refusal_before_start("https://open.spotify.com/playlist/37i9dQZF1DXcBWIGoYBM5M", false),
        None
    );
    assert_eq!(
        refusal_before_start(
            "https://music.youtube.com/playlist?list=PLx0sYbCqOb8TBPRdmBHs5Iftvv9TPboYG",
            false
        ),
        Some("needsExtension")
    );
    let share = "https://tv.example/octave/share/AbCdEfGhIjKlMnOpQrStUv";
    assert_eq!(refusal_before_start(share, false), Some("unsupported"));
    assert_eq!(refusal_before_start(share, true), None);
    assert_eq!(
        refusal_before_start("https://evil.example/x", true),
        Some("unsupported")
    );
    assert_eq!(start_refusal(Some("busy")), "busy");
    assert_eq!(start_refusal(Some("unsupported_url")), "unsupported");
    assert_eq!(start_refusal(Some("forbidden")), "failed");
    assert_eq!(start_refusal(Some("not_found")), "failed");
    assert_eq!(start_refusal(None), "network");
}
