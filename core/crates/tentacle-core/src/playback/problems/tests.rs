//! Les échecs par cause dits en mots (`classifyProblem.test.ts`, `describeProblem.test.ts`,
//! `problemDetails.test.ts`, `diagnose.test.ts`), et le diagnostic en deux temps autour des sondes,
//! que la parité ne rejoue pas (le TypeScript le mène en une fonction asynchrone).

use super::*;
use crate::playback::recovery::{PlaybackEngineFailure, PlaybackFailure, PlaybackFailureKind, PlaybackFailureTarget};

fn scene() -> PlaybackFailureScene {
    PlaybackFailureScene {
        has_stream_url: true,
        has_source_url: true,
        ..PlaybackFailureScene::default()
    }
}

fn mpv(message: &str) -> PlaybackFailure {
    PlaybackFailure::Engine {
        failure: PlaybackEngineFailure {
            status: None,
            kind: None,
            engine: "mpv".to_owned(),
            code: None,
            message: Some(message.to_owned()),
        },
    }
}

#[test]
fn a_stream_that_answers_but_does_not_decode_is_a_format_the_device_cannot_read() {
    let env = PlaybackDiagnosisEnv::default();
    let plan = plan_playback_diagnosis(&mpv("loading failed"), &scene(), &env);
    assert!(plan.probe_servers && plan.probe_stream && plan.probe_source);
    let answered = StreamProbe {
        answered: Some(true),
        ..StreamProbe::default()
    };
    let diagnosed = finish_playback_diagnosis(&plan, &scene(), &env, Some(Reachability::Ok), Some(&answered), None);
    assert_eq!(diagnosed.cause, ProblemCause::DecodeFailed);
    assert_eq!(diagnosed.context, ProblemContext::PlaybackStart);
}

#[test]
fn a_missing_source_file_is_the_root_cause_of_a_failed_conversion() {
    let scene = PlaybackFailureScene {
        transcoding: true,
        started: true,
        ..scene()
    };
    let env = PlaybackDiagnosisEnv {
        app: Some("Tentacle desktop 1.50.0".to_owned()),
        ..PlaybackDiagnosisEnv::default()
    };
    let plan = plan_playback_diagnosis(&mpv("HTTP error 500 Internal Server Error"), &scene, &env);
    let gone = StreamProbe {
        status: Some(404.0),
        ..StreamProbe::default()
    };
    let diagnosed = finish_playback_diagnosis(&plan, &scene, &env, Some(Reachability::Ok), None, Some(&gone));
    assert_eq!(diagnosed.cause, ProblemCause::FileMissing);
    assert_eq!(diagnosed.context, ProblemContext::PlaybackStopped);
    let keys: Vec<&str> = diagnosed.details.iter().map(|detail| detail.key.as_str()).collect();
    assert!(keys.contains(&"errors:detailSource") && keys.contains(&"errors:detailApp"));
}

#[test]
fn a_failed_request_is_never_probed_as_a_missing_file() {
    let report = PlaybackFailure::Request {
        error: serde_json::json!({ "status": 404, "message": "Not Found" }),
        target: PlaybackFailureTarget::Relayed,
        request: Some("GET /Items/1".to_owned()),
    };
    let plan = plan_playback_diagnosis(&report, &scene(), &PlaybackDiagnosisEnv::default());
    assert!(!plan.probe_source && !plan.probe_stream);
    let diagnosed = finish_playback_diagnosis(&plan, &scene(), &PlaybackDiagnosisEnv::default(), None, None, None);
    assert_eq!(diagnosed.cause, ProblemCause::ItemNotFound);
}

#[test]
fn a_kept_file_is_never_probed_on_the_network() {
    let scene = PlaybackFailureScene { local: true, ..scene() };
    let plan = plan_playback_diagnosis(&PlaybackFailure::MissingFile, &scene, &PlaybackDiagnosisEnv::default());
    assert!(!plan.probe_servers && !plan.probe_stream && !plan.probe_source);
    let diagnosed = finish_playback_diagnosis(&plan, &scene, &PlaybackDiagnosisEnv::default(), None, None, None);
    assert_eq!(diagnosed.context, ProblemContext::OfflinePlayback);
}

#[test]
fn back_leads_to_the_details_page_only_from_playback() {
    let model = describe_problem(&DescribeProblemInput {
        cause: ProblemCause::TranscodeFailed,
        context: ProblemContext::PlaybackStart,
        availability: Some(ProblemAvailability {
            can_lower_quality: Some(true),
            ..ProblemAvailability::default()
        }),
        details: None,
        values: None,
        presentation: None,
    });
    let labels: Vec<&str> = model.actions.iter().map(|action| action.label_key.as_str()).collect();
    // Trois gestes au plus, le principal d'abord ; « Autre version » n'aboutirait pas ici.
    assert_eq!(
        labels,
        [
            "errors:actionLowerQuality",
            "errors:actionRetry",
            "errors:actionBackToDetails"
        ]
    );
    assert_eq!(model.code, "playbackStart/transcodeFailed");
    assert_eq!(model.presentation, ProblemPresentation::Card);
}

#[test]
fn a_timeout_named_by_the_engine_wins_over_its_message() {
    assert_eq!(
        kind_from_text(Some("certificate"), Some("AbortError")),
        Some(PlaybackFailureKind::Timeout)
    );
    assert_eq!(
        kind_from_text(Some("DÉLAI dépassé"), None),
        Some(PlaybackFailureKind::Timeout)
    );
    assert_eq!(kind_from_text(Some(""), None), None);
}

#[test]
fn the_copied_text_says_what_why_then_the_details() {
    let model = describe_problem(&DescribeProblemInput {
        cause: ProblemCause::FileMissing,
        context: ProblemContext::PlaybackStart,
        availability: None,
        details: Some(problem_details(&ProblemFacts {
            status: Some(404.0),
            stream: Some(StreamForm::Direct),
            ..ProblemFacts::default()
        })),
        values: None,
        presentation: None,
    });
    let translate = |key: &str, values: &[(String, String)]| {
        let values: Vec<String> = values.iter().map(|(name, value)| format!("{name}={value}")).collect();
        format!("[{key}{}]", values.join(","))
    };
    assert_eq!(
        problem_copy_text(&model, &translate),
        "[errors:titlePlaybackStart]\n[errors:reasonFileMissing]\n[errors:detailHttpstatus=404]\n\
         [errors:detailStreamstream=[errors:streamDirect]]"
    );
}
