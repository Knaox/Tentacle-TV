//! Le repos de la sonde : elle renonce après quelques échecs sur le mobile, se tait app derrière, et
//! repart au retour. Le compte des requêtes vers l'adresse directe est la preuve.

use super::*;

/// Combien de fois l'adresse directe a été interrogée.
fn probes(host: &TestHost) -> usize {
    host.http.urls().iter().filter(|url| url.starts_with(LOCAL)).count()
}

fn app_active(host: &TestHost, active: bool) -> Value {
    host.ask(json!({ "domain": "session", "type": "appActive", "active": active }))["data"].clone()
}

/// Une session dont l'adresse publiée ne répond pas ; l'interrupteur la rend.
fn unreachable(platform: Platform) -> (TestHost, Rc<Cell<bool>>) {
    let host = TestHost::new();
    let down = local_switch(&host);
    down.set(true);
    server_publishes(&host, Some(LOCAL), None);
    jellyfin_answers(&host, TEST_SERVER_ID, open_policy());
    server_session(&host, platform, TEST_TOKEN);
    (host, down)
}

#[test]
fn a_phone_gives_up_after_four_silent_probes_and_a_desktop_never_does() {
    let (host, _down) = unreachable(Platform::Mobile);
    assert_eq!(probes(&host), 1);
    host.advance(30_000 + 60_000 + 120_000);
    assert_eq!(probes(&host), 4);
    host.advance(6 * 60 * 60 * 1_000);
    assert_eq!(probes(&host), 4, "six heures de repos : plus une requête");
    assert_eq!(kind_and_reason(&host), ("relay".to_owned(), "unreachable".to_owned()));

    let (host, _down) = unreachable(Platform::Desktop);
    host.advance(210_000 + 10 * 300_000);
    assert_eq!(
        probes(&host),
        14,
        "le bureau sonde comme avant : toutes les cinq minutes"
    );
}

#[test]
fn a_phone_that_gave_up_tries_again_when_the_app_comes_back_or_the_network_changes() {
    let (host, down) = unreachable(Platform::Mobile);
    host.advance(24 * 60 * 60 * 1_000);
    assert_eq!(probes(&host), 4);
    app_active(&host, false);
    app_active(&host, true);
    host.settle();
    assert_eq!(probes(&host), 5, "le retour relance une sonde");
    host.advance(24 * 60 * 60 * 1_000);
    assert_eq!(probes(&host), 8, "la patience repart de zéro, et s'épuise encore");

    down.set(false);
    host.ask(json!({ "domain": "session", "type": "networkChanged" }));
    host.settle();
    assert_eq!(kind_and_reason(&host), ("direct".to_owned(), "reachable".to_owned()));
}

#[test]
fn nothing_leaves_while_the_app_is_behind() {
    let (host, down) = unreachable(Platform::Mobile);
    app_active(&host, false);
    host.advance(24 * 60 * 60 * 1_000);
    assert_eq!(probes(&host), 1, "derrière : la sonde programmée est annulée");
    host.ask(json!({ "domain": "session", "type": "networkChanged" }));
    host.advance(60_000);
    assert_eq!(probes(&host), 1, "un réseau qui change derrière attend le retour");

    down.set(false);
    app_active(&host, true);
    host.settle();
    assert_eq!(kind_and_reason(&host), ("direct".to_owned(), "reachable".to_owned()));
}

#[test]
fn a_direct_route_that_falls_behind_goes_to_the_relay_and_is_tried_again_on_return() {
    let host = direct_beside_server();
    let down = local_switch(&host);
    host.http
        .json(HttpMethod::Get, "/api/jellyfin/Items", 200, r#"{"Items":[1]}"#);
    app_active(&host, false);
    assert_eq!(
        kind_and_reason(&host).0,
        "direct",
        "passer derrière ne change pas la route"
    );
    down.set(true);
    let context = host.context();
    let items: Value = host.block_on(context.jellyfin().unwrap().get("/Items", &[])).unwrap();
    assert_eq!(items["Items"], json!([1]));
    let before = probes(&host);
    host.advance(3_600_000);
    assert_eq!(probes(&host), before);
    down.set(false);
    app_active(&host, true);
    host.settle();
    assert_eq!(kind_and_reason(&host).0, "direct");
}

#[test]
fn coming_back_asks_nothing_when_the_route_is_settled() {
    // La session, elle, se vérifie (`session/validate.rs`) : ce n'est pas la route.
    let asked = |host: &TestHost| {
        let urls = host.http.urls();
        urls.iter().filter(|url| !url.ends_with("/api/auth/refresh")).count()
    };
    // En direct, joignable : rien à revoir.
    let host = direct_beside_server();
    let before = asked(&host);
    app_active(&host, false);
    app_active(&host, true);
    host.settle();
    assert_eq!(asked(&host), before);

    // Un relais par construction (rien de publié), une session directe, personne.
    let host = TestHost::with_server_session();
    host.settle();
    let before = asked(&host);
    app_active(&host, false);
    app_active(&host, true);
    host.settle();
    assert_eq!(asked(&host), before);
    let host = TestHost::with_direct_session();
    app_active(&host, false);
    assert_eq!(app_active(&host, true)["reason"], "directSession");
    let host = TestHost::new();
    app_active(&host, false);
    assert_eq!(app_active(&host, true)["reason"], "noSession");
}

#[test]
fn an_app_that_says_twice_it_is_in_front_does_not_start_a_second_probe() {
    let (host, _down) = unreachable(Platform::Mobile);
    app_active(&host, true);
    app_active(&host, true);
    host.settle();
    assert_eq!(probes(&host), 1, "la sonde déjà programmée garde son tour");
}
