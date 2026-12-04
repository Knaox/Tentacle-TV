//! La proposition du code PIN à la connexion : quand elle paraît, ce que fait chaque réponse, et
//! sa lecture par le moteur (`pinProposal`, `pinProposalDismiss`) face à un serveur.

use serde_json::{Value, json};

use super::pin_reminder::FamilyPinReminder;
use super::pin_startup::{
    PinStartupChoice, PinStartupScene, PinStartupStep, pin_startup_effect, pin_startup_proposes, pin_startup_step,
};
use crate::host::HttpMethod;
use crate::host::testing::TestHost;

fn calm() -> PinStartupScene {
    PinStartupScene {
        signed_in: true,
        ..PinStartupScene::default()
    }
}

#[test]
fn it_reads_only_a_calm_signed_in_app() {
    assert_eq!(pin_startup_step(&calm()), PinStartupStep::Read);
    for busy in [
        PinStartupScene {
            offline: true,
            ..calm()
        },
        PinStartupScene {
            entry_screen: true,
            ..calm()
        },
        PinStartupScene {
            covered: true,
            ..calm()
        },
    ] {
        assert_eq!(pin_startup_step(&busy), PinStartupStep::Wait, "{busy:?}");
    }
}

#[test]
fn it_is_decided_once_per_session_and_never_without_one() {
    assert_eq!(
        pin_startup_step(&PinStartupScene {
            settled: true,
            ..calm()
        }),
        PinStartupStep::Done
    );
    assert_eq!(pin_startup_step(&PinStartupScene::default()), PinStartupStep::Done);
}

#[test]
fn it_never_shows_on_a_doubt() {
    let startup = FamilyPinReminder {
        card: true,
        startup: true,
    };
    let card_only = FamilyPinReminder {
        card: true,
        startup: false,
    };
    assert!(pin_startup_proposes(Some(&startup)));
    assert!(!pin_startup_proposes(Some(&card_only)));
    assert!(!pin_startup_proposes(None));
}

#[test]
fn only_never_hides_it_for_the_account() {
    let set = pin_startup_effect(PinStartupChoice::Set);
    assert!(set.open_pin_editor && !set.dismiss_for_account);
    let later = pin_startup_effect(PinStartupChoice::Later);
    assert!(!later.open_pin_editor && !later.dismiss_for_account);
    let never = pin_startup_effect(PinStartupChoice::Never);
    assert!(!never.open_pin_editor && never.dismiss_for_account);
}

fn overview(has_pin: bool, personal: bool, family: bool) -> String {
    let family = if family {
        json!({ "role": "member", "owner": { "userId": "u0", "name": "Léa" },
            "profiles": [{ "userId": "u0", "kind": "owner" }, { "userId": "u1", "kind": "member" }] })
    } else {
        Value::Null
    };
    json!({
        "account": { "reviewAccount": false, "personalSession": personal, "hasPin": has_pin },
        "switches": { "families": true, "guests": true },
        "family": family,
        "incoming": [],
    })
    .to_string()
}

const HINTS_OPEN: &str = r#"{"dismissed":[],"marks":{},"known":["trailerHelp","familyPin"]}"#;
const HINTS_HIDDEN: &str = r#"{"dismissed":["familyPin"],"marks":{},"known":["trailerHelp","familyPin"]}"#;

fn proposal(host: &TestHost) -> Value {
    host.ask(json!({ "domain": "family", "type": "pinProposal" }))
}

fn host_with(overview_body: &str, hints: &str) -> TestHost {
    let host = TestHost::with_server_session();
    host.http.json(HttpMethod::Get, "/api/family", 200, overview_body);
    host.http.json(HttpMethod::Get, "/api/preferences/hints", 200, hints);
    host
}

#[test]
fn a_member_without_a_pin_gets_the_proposal() {
    let reply = proposal(&host_with(&overview(false, true, true), HINTS_OPEN));
    assert_eq!(reply["status"], "ok", "{reply}");
    assert_eq!(reply["data"], json!({ "card": true, "startup": true }));
}

#[test]
fn hidden_for_the_account_only_the_card_remains() {
    let reply = proposal(&host_with(&overview(false, true, true), HINTS_HIDDEN));
    assert_eq!(reply["data"], json!({ "card": true, "startup": false }));
}

#[test]
fn a_pin_a_profile_session_or_no_family_keeps_it_silent() {
    let silent = json!({ "card": false, "startup": false });
    for body in [
        overview(true, true, true),
        overview(false, false, true),
        overview(false, true, false),
    ] {
        let reply = proposal(&host_with(&body, HINTS_OPEN));
        assert_eq!(reply["data"], silent, "{body}");
    }
}

#[test]
fn a_server_that_cannot_keep_the_hint_never_proposes() {
    // Sans `familyPin` dans `known`, « Ne plus afficher » échouerait : pas de fenêtre.
    let old = r#"{"dismissed":[],"marks":{},"known":["trailerHelp"]}"#;
    let reply = proposal(&host_with(&overview(false, true, true), old));
    assert_eq!(reply["data"], json!({ "card": true, "startup": false }));
    // Un serveur d'avant la Famille : rien, sans erreur.
    let host = TestHost::with_server_session();
    host.http.json(HttpMethod::Get, "/api/family", 404, "{}");
    let none = proposal(&host);
    assert_eq!(
        (&none["status"], &none["data"]),
        (&json!("ok"), &json!({ "card": false, "startup": false }))
    );
}

#[test]
fn never_show_again_is_kept_by_the_account() {
    let host = TestHost::with_server_session();
    host.http
        .json(HttpMethod::Put, "/api/preferences/hints/familyPin", 200, HINTS_HIDDEN);
    let reply = host.ask(json!({ "domain": "family", "type": "pinProposalDismiss" }));
    assert_eq!(reply["status"], "ok", "{reply}");
    let sent = host.http.requests();
    let put = sent
        .iter()
        .find(|request| request.method == HttpMethod::Put)
        .expect("le rappel part au serveur");
    assert!(put.url.ends_with("/api/preferences/hints/familyPin"), "{}", put.url);
    assert_eq!(
        serde_json::from_slice::<Value>(put.body.as_deref().unwrap_or_default()).ok(),
        Some(json!({ "dismissed": true }))
    );
}
