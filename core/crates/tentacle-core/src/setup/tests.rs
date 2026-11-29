//! La parité de l'assistant : le parcours et l'aide contre les cas communs
//! (`setupFlow.parity.test.ts`) ; la règle des écrans et l'état, qui vivent
//! dans `apps/web` (gelé : aucun test de parité ne peut s'y poser), par la
//! TRANSCRIPTION de leurs tests (`wizardModel.test.ts`, `wizardState.test.ts`).

use serde::Deserialize;
use serde_json::{Value, json};

use super::flow::*;
use super::help::{setup_doc_url, setup_help, setup_help_topic};
use super::model::*;
use crate::parity;

#[test]
fn flow_matches_typescript() {
    for case in parity::load::<SetupFlowShape, Value>("setup/flow.cases.json") {
        let steps = setup_flow_steps(&case.input);
        let moves: Vec<Value> = SetupStep::ALL
            .iter()
            .map(|step| json!({ "step": step, "previous": previous_step(&steps, *step), "next": next_step(&steps, *step) }))
            .collect();
        let rendered = json!({ "steps": steps, "length": setup_flow_length(&case.input), "moves": moves });
        parity::assert_same_json(&rendered, &case.expected, &case.name);
    }
}

const ACTIONS: [&str; 15] = [
    "select",
    "initialize",
    "connect",
    "verify",
    "browse",
    "createLibraries",
    "readLibraries",
    "advice",
    "segments",
    "tmdb",
    "complete",
    "detectJellyfin",
    "installJellyfin",
    "startJellyfin",
    "pickFolder",
];

#[test]
fn stage_and_actions_match_typescript() {
    for case in parity::load::<SetupFlowState, Value>("setup/stage.cases.json") {
        let allowed: Vec<&str> = ACTIONS
            .into_iter()
            .filter(|a| setup_action_allowed(a, &case.input))
            .collect();
        let rendered = json!({ "stage": setup_stage(&case.input), "allowed": allowed });
        parity::assert_same_json(&rendered, &case.expected, &case.name);
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct HelpInput {
    step: SetupStep,
    no_libraries: bool,
    packaging: Option<String>,
    language: String,
}

#[test]
fn help_matches_typescript() {
    for case in parity::load::<HelpInput, Value>("setup/help.cases.json") {
        let i = case.input;
        let topic = setup_help_topic(i.step, i.no_libraries, i.packaging.as_deref());
        let url = topic.and_then(|topic| setup_doc_url(topic, &i.language));
        let rendered = json!({ "questions": setup_help(i.step), "topic": topic, "url": url });
        parity::assert_same_json(&rendered, &case.expected, &case.name);
    }
    for case in parity::load::<Value, Value>("setup/docs.cases.json") {
        let topic = case.input["topic"].as_str().unwrap();
        let rendered = json!({ "fr": setup_doc_url(topic, "fr"), "en": setup_doc_url(topic, "en-GB") });
        parity::assert_same_json(&rendered, &case.expected, &case.name);
    }
}

pub(super) fn selection(path: &str, in_stack: bool) -> Value {
    let url = if in_stack {
        "http://jellyfin:8096"
    } else {
        "http://192.168.1.20:8096"
    };
    json!({ "url": url, "serverId": "id", "serverName": "Salon", "version": "10.11.11", "inStack": in_stack, "path": path })
}

pub(super) fn ctx(flow: Value, over: Value) -> Value {
    let mut context = json!({
        "deployment": "docker", "stack": "full", "provisioner": "docker-sibling",
        "jellyfin": { "url": null, "configured": false, "claimed": true, "joined": false, "clientUrl": "http://192.168.1.20:47896" },
        "mediaHostPath": "./media", "mediaFolders": { "root": "/media", "movies": "/media/films", "tvshows": "/media/series" },
        "flow": flow,
    });
    for (key, value) in over.as_object().cloned().unwrap_or_default() {
        context[key] = value;
    }
    context
}

pub(super) fn flow(selection: Value, linked: bool, extra: Value) -> Value {
    let mut flow = json!({ "databasePending": false, "selection": selection, "linked": linked });
    for (key, value) in extra.as_object().cloned().unwrap_or_default() {
        flow[key] = value;
    }
    flow
}

fn read(context: &Value) -> ContextRead {
    ContextRead::parse(context).unwrap()
}

fn steps(needs_code: bool, context: &Value) -> Vec<SetupStep> {
    setup_flow_steps(&flow_shape(needs_code, Some(&read(context))))
}

#[test]
fn wizard_model_as_the_web_tests_it() {
    use SetupStep::*;
    let none = ctx(flow(Value::Null, false, json!({})), json!({}));
    assert_eq!(steps(false, &none), vec![Welcome, Jellyfin]);
    assert_eq!(setup_flow_length(&flow_shape(true, Some(&read(&none)))), 9);
    let configured = ctx(flow(selection("configured", false), false, json!({})), json!({}));
    assert_eq!(
        steps(true, &configured),
        vec![Welcome, Code, Jellyfin, SignIn, Recommended, Recap, Apply, Remote, Done]
    );
    let empty = ctx(
        flow(selection("configured", false), true, json!({ "noLibraries": true })),
        json!({}),
    );
    assert_eq!(resume_step(&read(&empty), true), Libraries);
    assert!(creates_libraries(Some(&read(&empty))));
    assert_eq!(
        resume_step(
            &read(&ctx(flow(selection("fresh", true), true, json!({})), json!({}))),
            false
        ),
        Account
    );
    assert!(shows_chosen_server(Libraries, Some(SetupPath::Configured), true));
    assert!(!shows_chosen_server(Libraries, Some(SetupPath::Configured), false));
    assert!(shows_chosen_server(Recap, Some(SetupPath::Fresh), false));
    assert!(!shows_chosen_server(Done, Some(SetupPath::Fresh), false));
    let tmdb = ctx(
        flow(
            selection("fresh", true),
            true,
            json!({ "tmdb": { "configured": false } }),
        ),
        json!({}),
    );
    assert_eq!(steps(false, &tmdb)[4], Tmdb);
    assert_eq!(
        default_locale(Some("fr-CH")),
        WizardLocale {
            language: "fr".into(),
            country: "CH".into()
        }
    );
    assert_eq!(
        default_locale(Some("ja-JP")),
        WizardLocale {
            language: "en".into(),
            country: "US".into()
        }
    );
    assert_eq!(default_locale(None).country, "US");
    assert_eq!(ui_culture_of("pt"), "pt-PT");
    let full = read(&none);
    let plans = default_libraries(Some(&full), &[], "Films", "Séries", true);
    assert_eq!(
        plans.iter().map(|p| p.paths[0].as_str()).collect::<Vec<_>>(),
        ["/media/films", "/media/series"]
    );
    let taken = [ExistingLibrary {
        name: "films".into(),
        kind: None,
        paths: vec!["/x".into()],
    }];
    assert_eq!(default_libraries(None, &taken, "Films", "Séries", true).len(), 1);
    assert_eq!(host_media_paths(Some(&full)), ["./media/films", "./media/series"]);
    assert!(
        host_media_paths(Some(&read(&ctx(
            flow(Value::Null, false, json!({})),
            json!({ "mediaHostPath": null })
        ))))
        .is_empty()
    );
    assert!(
        is_valid_library_name("Films 4K") && !is_valid_library_name(" Films") && !is_valid_library_name("Films/Séries")
    );
    assert!(!is_valid_library_name(""));
    assert_eq!(
        code_from_hash("#code=2yk6-bxz1-d0d4").as_deref(),
        Some("2YK6-BXZ1-D0D4")
    );
    assert_eq!(
        code_from_hash("#autre=1&code=2YK6BXZ1D0D4").as_deref(),
        Some("2YK6BXZ1D0D4")
    );
    assert_eq!(code_from_hash("#rien"), None);
}
