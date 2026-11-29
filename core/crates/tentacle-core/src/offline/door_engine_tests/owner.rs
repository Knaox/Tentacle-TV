//! À qui appartient le hors ligne, par la porte : au compte de l'APPAREIL —
//! jamais au profil ouvert par « Qui regarde ? », jamais au compte d'avant.

use serde_json::json;

use super::kit::{Bench, cut, of_type, original, transfer};
use crate::host::testing::TEST_TOKEN;

const PROFILE: &str = "22222222222222222222222222222222";

/// « Qui regarde ? » ouvre un profil : la session active devient la sienne,
/// celle du compte est mise de côté — ce que l'app écrit aujourd'hui.
fn enter_profile(bench: &Bench, stash: serde_json::Value) {
    let platform = &bench.host.platform;
    platform.set_item("tentacle_account_session", &stash.to_string());
    let marker = json!({ "id": PROFILE, "name": "Léa", "kind": "member", "color": "#a855f7" });
    platform.set_item("tentacle_profile_session", &marker.to_string());
    platform.set_item("tentacle_token", "jeton-du-profil");
    platform.set_item("tentacle_user", &json!({ "Id": PROFILE, "Name": "Léa" }).to_string());
    let restored = bench.host.ask(json!({ "domain": "session", "type": "restore" }));
    assert_eq!(restored["data"]["userId"], PROFILE, "{restored}");
}

/// La réserve du mobile et du bureau : le jeton du compte, et son `tentacle_user`.
fn local_stash(bench: &Bench) -> serde_json::Value {
    let account = bench.host.platform.item("tentacle_user").expect("le compte");
    json!({ "token": TEST_TOKEN, "user": account })
}

#[test]
fn during_a_profile_session_the_engine_keeps_running_for_the_account_of_the_device() {
    let bench = Bench::server();
    bench.open(json!({}));
    let file = bench.keep(original("film", 8));
    let (_, request) = transfer(&bench.events());
    let stash = local_stash(&bench);
    enter_profile(&bench, stash);
    bench.events();

    // Sans qu'on le lui demande, la prochaine intention relit à qui appartient
    // le hors ligne : la liste reste celle du COMPTE, et rien n'est relancé.
    let list = bench.ask("list", json!({}));
    assert_eq!(list.as_array().map(Vec::len), Some(1));
    assert_eq!(list[0]["itemId"], "film");
    assert!(of_type(&bench.events(), "transfer").is_empty());
    let status = bench.ask("engineStatus", json!({}));
    assert_eq!(
        (&status["started"], &status["source"]),
        (&json!(true), &json!("tentacle"))
    );

    // Une coupure, puis la relance : le jeton du compte, jamais celui du profil.
    bench.write(&request, b"film");
    bench.outcome(file, cut(4));
    bench.host.advance(5_000);
    let (_, resumed) = transfer(&bench.events());
    assert_eq!(resumed["headers"]["Authorization"], format!("Bearer {TEST_TOKEN}"));
    assert_eq!(resumed["resumeFrom"], 4);
    // Un titre gardé pendant le profil l'est au nom du compte de l'appareil.
    bench.keep(original("suite", 4));
    let entry = bench.state("suite");
    assert_eq!(entry["status"], "queued");
}

#[test]
fn a_profile_whose_account_token_is_held_elsewhere_starts_nothing() {
    let bench = Bench::server();
    bench.open(json!({}));
    bench.keep(original("film", 8));
    bench.events();
    // Le navigateur : le serveur tient le jeton du compte en réserve, la page ne l'a pas.
    let account = bench.host.platform.item("tentacle_user").expect("le compte");
    enter_profile(&bench, json!({ "held": "server", "user": account }));
    let status = bench.ask("engineRefreshProvider", json!({}));
    assert_eq!((&status["source"], &status["pending"]), (&json!(null), &json!(0)));
    // Les titres du compte se lisent toujours ; un autre titre entre en file et attend.
    bench.keep(original("suite", 4));
    assert!(of_type(&bench.events(), "transfer").is_empty());
    assert_eq!(bench.ask("list", json!({})).as_array().map(Vec::len), Some(2));
}

#[test]
fn another_account_never_sees_nor_keeps_in_the_name_of_the_one_before() {
    let bench = Bench::server();
    bench.open(json!({}));
    bench.keep(original("film", 8));
    assert_eq!(bench.ask("list", json!({})).as_array().map(Vec::len), Some(1));
    // Un autre compte se connecte sur l'appareil, sans que l'hôte prévienne le moteur.
    let platform = &bench.host.platform;
    platform.set_item("tentacle_token", "jeton-de-l-autre");
    platform.set_item("tentacle_user", &json!({ "Id": PROFILE, "Name": "Autre" }).to_string());
    bench.host.ask(json!({ "domain": "session", "type": "restore" }));
    bench.events();
    assert_eq!(bench.ask("list", json!({})), json!([]));
    // Le moteur redémarre pour lui : son jeton, pas celui d'avant.
    bench.keep(original("autre", 4));
    let status = bench.ask("engineStatus", json!({}));
    assert_eq!(status["started"], true);

    // Plus de session du tout : rien ne se montre, rien ne part.
    crate::session::install(&bench.host.context(), None);
    assert_eq!(bench.reply("list", json!({}))["code"], "no_session");
    let status = bench.ask("engineStatus", json!({}));
    assert_eq!(
        (&status["source"], &status["started"], &status["pending"]),
        (&json!(null), &json!(false), &json!(0))
    );
}
