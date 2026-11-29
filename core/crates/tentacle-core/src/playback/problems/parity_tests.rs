//! La parité des échecs par cause avec le TypeScript (`problems.parity.test.ts`, shared) : la cause,
//! le message, le code relu, les détails, les jetons masqués, les sondes — cas communs
//! `core/parity/playback/problems.*.cases.json`.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::classify::{classify_problem, kind_from_text};
use super::describe::{DescribeProblemInput, describe_problem, parse_problem_code, problem_code};
use super::details::problem_details;
use super::probes::{
    first_playlist_entry, resolve_playlist_entry, should_probe_source, should_probe_stream, with_probes,
};
use super::raw::{ProblemFacts, RawProblem, Reachability, StreamProbe};
use super::redact::redact_secrets;
use super::types::{ProblemCause, ProblemContext};
use crate::parity;
use crate::playback::recovery::PlaybackFailureKind;
use crate::playback::recovery::parity_json::assert_same_json;

#[derive(Serialize)]
struct Classified {
    kind: Option<PlaybackFailureKind>,
    cause: ProblemCause,
}

#[test]
fn the_cause_matches_the_typescript_rule() {
    let cases = parity::load::<RawProblem, Value>("playback/problems.classify.cases.json");
    assert!(cases.len() > 900, "cas de la cause : {}", cases.len());
    for case in &cases {
        let raw = &case.input;
        let actual = Classified {
            kind: kind_from_text(raw.message.as_deref(), raw.name.as_deref()),
            cause: classify_problem(raw),
        };
        assert_same_json(&actual, &case.expected, &case.name);
    }
}

#[test]
fn the_message_matches_the_typescript_rule() {
    let cases = parity::load::<DescribeProblemInput, Value>("playback/problems.describe.cases.json");
    assert!(cases.len() >= 63 * 4, "cas du message : {}", cases.len());
    for case in &cases {
        assert_same_json(&describe_problem(&case.input), &case.expected, &case.name);
    }
}

#[derive(Serialize)]
struct ReadCode {
    context: ProblemContext,
    cause: ProblemCause,
    code: String,
}

#[test]
fn a_support_code_is_read_back_as_the_typescript_reads_it() {
    for case in parity::load::<String, Value>("playback/problems.code.cases.json") {
        let (context, cause) = parse_problem_code(&case.input);
        let actual = ReadCode {
            context,
            cause,
            code: problem_code(context, cause),
        };
        assert_same_json(&actual, &case.expected, &case.name);
    }
}

#[test]
fn the_details_match_the_typescript_rule() {
    for case in parity::load::<ProblemFacts, Value>("playback/problems.details.cases.json") {
        assert_same_json(&problem_details(&case.input), &case.expected, &case.name);
    }
}

#[test]
fn secrets_are_masked_as_the_typescript_masks_them() {
    for case in parity::load::<String, Value>("playback/problems.redact.cases.json") {
        assert_same_json(&redact_secrets(&case.input), &case.expected, &case.name);
    }
}

#[derive(Deserialize)]
struct ProbesInput {
    raw: RawProblem,
    reachability: Option<Reachability>,
    stream: Option<StreamProbe>,
    source: Option<StreamProbe>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Probed {
    should_probe_stream: bool,
    should_probe_source: bool,
    probed: RawProblem,
}

#[test]
fn the_probes_match_the_typescript_rule() {
    for case in parity::load::<ProbesInput, Value>("playback/problems.probes.cases.json") {
        let input = &case.input;
        let actual = Probed {
            should_probe_stream: should_probe_stream(&input.raw),
            should_probe_source: should_probe_source(&input.raw),
            probed: with_probes(
                &input.raw,
                input.reachability,
                input.stream.as_ref(),
                input.source.as_ref(),
            ),
        };
        assert_same_json(&actual, &case.expected, &case.name);
    }
}

#[derive(Deserialize)]
struct PlaylistInput {
    entry: String,
    base: String,
    playlist: String,
}

#[derive(Serialize)]
struct Playlist {
    resolved: String,
    first: Option<String>,
}

#[test]
fn hls_lists_are_followed_as_the_typescript_follows_them() {
    for case in parity::load::<PlaylistInput, Value>("playback/problems.playlist.cases.json") {
        let input = &case.input;
        let actual = Playlist {
            resolved: resolve_playlist_entry(&input.entry, &input.base),
            first: first_playlist_entry(&input.playlist, &input.base),
        };
        assert_same_json(&actual, &case.expected, &case.name);
    }
}
