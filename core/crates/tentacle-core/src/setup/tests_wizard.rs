//! L'état de l'assistant, transcrit de `wizardState.test.ts` (apps/web, gelé), et la porte.

use serde_json::{Value, json};

use super::flow::SetupStep;
use super::model::default_locale;
use super::tests::{ctx, flow, selection};
use super::wizard::{WizardAction, WizardData, WizardState, wizard_reduce};

fn run(state: WizardState, actions: Vec<Value>) -> WizardState {
    actions.into_iter().fold(state, |state, action| {
        wizard_reduce(&state, serde_json::from_value::<WizardAction>(action).unwrap())
    })
}

fn start() -> WizardState {
    let mut data = WizardData::initial(default_locale(Some("fr-FR")));
    data.needs_code = false;
    WizardState {
        step: SetupStep::Welcome,
        data,
    }
}

#[test]
fn wizard_state_as_the_web_tests_it() {
    use SetupStep::*;
    let pile = selection("fresh", true);
    let salon = selection("configured", false);
    let c = |selection: &Value, linked: bool| ctx(flow(selection.clone(), linked, json!({})), json!({}));
    let enter = json!({ "type": "enter", "context": c(&Value::Null, false), "step": "jellyfin" });
    // Rien de choisi : rien au-delà de « Jellyfin ».
    let entered = run(
        start(),
        vec![
            enter.clone(),
            json!({ "type": "go", "step": "account" }),
            json!({ "type": "next" }),
        ],
    );
    assert_eq!(entered.step, Jellyfin);
    // Neuf : compte, bibliothèques, récapitulatif ; le retour ne remonte que par eux.
    let fresh = run(
        start(),
        vec![
            enter.clone(),
            json!({ "type": "choose", "context": c(&pile, false) }),
            json!({ "type": "patch", "data": { "context": c(&pile, true) } }),
            json!({ "type": "next" }),
            json!({ "type": "next" }),
        ],
    );
    assert_eq!(fresh.step, Recap);
    assert_eq!(
        run(fresh.clone(), vec![json!({ "type": "go", "step": "signIn" })]).step,
        Recap
    );
    let back = |state: WizardState| run(state, vec![json!({ "type": "back" })]);
    assert_eq!(back(fresh.clone()).step, Libraries);
    assert_eq!(back(back(back(fresh))).step, Jellyfin);
    // Un AUTRE Jellyfin : ce qui valait pour l'ancien est oublié.
    let before = run(
        start(),
        vec![
            enter.clone(),
            json!({ "type": "choose", "context": c(&pile, false) }),
            json!({ "type": "patch", "data": { "credentials": { "username": "u", "password": "x" },
            "plans": [{ "name": "Films", "type": "movies", "paths": ["/media/films"] }] } }),
        ],
    );
    let switched = run(
        before.clone(),
        vec![json!({ "type": "choose", "context": c(&salon, false) })],
    );
    assert_eq!(switched.step, SignIn);
    assert!(switched.data.credentials.is_none() && switched.data.plans.is_empty());
    // Le même rechoisi : rien n'est oublié.
    let same = run(before, vec![json!({ "type": "choose", "context": c(&pile, true) })]);
    assert!(same.data.credentials.is_some());
    // Un écran de reprise hors parcours : le choix du Jellyfin à sa place.
    let lost = run(
        start(),
        vec![json!({ "type": "enter", "context": c(&Value::Null, false), "step": "libraries" })],
    );
    assert_eq!(lost.step, Jellyfin);
    // La clé TMDB : après le dernier écran du parcours, vers le récapitulatif.
    let tmdb = ctx(flow(salon, true, json!({ "tmdb": { "configured": false } })), json!({}));
    let at = run(
        start(),
        vec![
            json!({ "type": "enter", "context": tmdb, "step": "recommended" }),
            json!({ "type": "next" }),
        ],
    );
    assert_eq!(at.step, Tmdb);
    assert_eq!(run(at.clone(), vec![json!({ "type": "next" })]).step, Recap);
    assert_eq!(back(at).step, Recommended);
}

#[test]
fn wizard_through_the_door_hides_the_password() {
    let host = crate::host::testing::TestHost::new();
    host.ask(json!({ "domain": "setup", "type": "wizardStart", "browserLanguage": "fr-FR", "needsCode": false }));
    let patch =
        json!({ "type": "patch", "data": { "credentials": { "username": "u", "password": "secret-de-test" } } });
    let reply = host.ask(json!({ "domain": "setup", "type": "wizardAction", "action": patch, "language": "fr" }));
    let text = reply.to_string();
    assert!(text.contains("\"hasCredentials\":true"), "{text}");
    assert!(!text.contains("secret-de-test"), "{text}");
    assert!(text.contains("help_welcome_what"), "{text}");
}
