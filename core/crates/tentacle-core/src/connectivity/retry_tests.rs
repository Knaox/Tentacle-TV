//! « Réessayer » par la porte (K-2) : l'attente se voit dès le geste, l'essai est borné, le verdict
//! est dit — sur le faux serveur du sondeur, dont on règle la santé et la LENTEUR.

use serde_json::{Value, json};

use super::retry::{RETRY_BUDGET_MS, RETRY_VERDICT_MS};
use super::tests::{Health, ask, bench};
use crate::host::testing::TestHost;

/// Le sondeur démarré, puis hors ligne de lui-même (deux sondes en échec).
fn gone_offline() -> (TestHost, std::rc::Rc<std::cell::Cell<Health>>) {
    let (host, health) = bench();
    ask(&host, "start", json!({ "onlineIntervalMs": 90_000 }));
    host.advance(1_000);
    health.set(Health::Down);
    ask(&host, "probe", json!({}));
    let view = ask(&host, "probe", json!({}));
    assert_eq!(view["data"]["state"], "offline-auto", "{view}");
    assert!(view["data"]["retry"].is_null());
    (host, health)
}

fn view(host: &TestHost) -> Value {
    ask(host, "view", json!({}))["data"].clone()
}

/// Le geste, lancé sans l'attendre : ce que la vue dit PENDANT l'essai se relit.
fn click_retry(host: &TestHost) {
    let core = host.core();
    let _gesture = host.spawn(async move {
        core.dispatch(r#"{"domain":"connectivity","type":"retry"}"#).await;
    });
    host.settle();
}

#[test]
fn the_wait_shows_from_the_click_then_the_verdict_is_said_and_fades() {
    let (host, _) = gone_offline();
    // Un lien faible : chaque réponse met 4 s.
    host.http.latency(&host.time, 4_000);
    click_retry(&host);
    let waiting = view(&host);
    assert_eq!(
        waiting["retry"], "checking",
        "l'attente se voit dès le geste : {waiting}"
    );
    assert_eq!(waiting["state"], "offline-auto");
    host.advance(3_900);
    assert_eq!(view(&host)["retry"], "checking");
    // La réponse (500) arrive : le verdict est dit, avec la cause de la vue.
    host.advance(200);
    let said = view(&host);
    assert_eq!(said["retry"], "stillOffline", "{said}");
    assert_eq!(said["case"], "server");
    // Puis il s'efface de lui-même ; l'état, lui, reste.
    host.advance(RETRY_VERDICT_MS);
    let after = view(&host);
    assert!(after["retry"].is_null(), "{after}");
    assert_eq!(after["state"], "offline-auto");
}

#[test]
fn an_answering_server_is_confirmed_at_once_without_gap_nor_dwell() {
    let (host, health) = gone_offline();
    // Le serveur revient : hors ligne depuis un instant seulement (le temps de séjour du fond, 10 s,
    // n'est pas passé), et pourtant le geste ramène en ligne tout de suite — deux réponses de suite.
    health.set(Health::Fine);
    let before = host.elapsed_ms();
    let done = ask(&host, "retry", json!({}));
    assert_eq!(done["data"]["state"], "online", "{done}");
    assert!(done["data"]["retry"].is_null());
    assert!(done["data"]["case"].is_null());
    assert_eq!(host.elapsed_ms(), before, "ni écart de confirmation ni attente");
}

#[test]
fn the_wait_is_bounded_whatever_the_link_does() {
    let (host, health) = gone_offline();
    // Le serveur répond, mais si lentement que la confirmation dépasserait la borne.
    health.set(Health::Fine);
    host.http.latency(&host.time, 4_500);
    let before = host.elapsed_ms();
    let done = ask(&host, "retry", json!({}));
    assert_eq!(host.elapsed_ms() - before, RETRY_BUDGET_MS, "la borne est tenue");
    assert_eq!(done["data"]["retry"], "stillOffline", "{done}");
    // Les sondes lâchées par la borne finissent derrière : le sondeur n'est pas resté « occupé »,
    // et le retour en ligne se constate de lui-même (le verdict s'efface avec lui).
    host.advance(30_000);
    let later = view(&host);
    assert_eq!(later["state"], "online", "{later}");
    assert!(later["retry"].is_null());
}

#[test]
fn a_second_click_while_checking_changes_nothing_and_the_manual_mode_has_no_retry() {
    let (host, _) = gone_offline();
    host.http.latency(&host.time, 2_000);
    click_retry(&host);
    click_retry(&host);
    assert_eq!(view(&host)["retry"], "checking");
    host.advance(2_100);
    assert_eq!(view(&host)["retry"], "stillOffline");
    // Passer hors ligne À LA MAIN efface le verdict ; « Réessayer » n'y a pas d'objet (rien ne part).
    host.http.latency(&host.time, 0);
    ask(&host, "setManual", json!({ "on": true }));
    assert!(view(&host)["retry"].is_null());
    let requests = host.http.requests().len();
    let manual = ask(&host, "retry", json!({}));
    assert_eq!(manual["data"]["state"], "offline-manual", "{manual}");
    assert!(manual["data"]["retry"].is_null());
    assert_eq!(host.http.requests().len(), requests, "aucune requête en mode manuel");
}

#[test]
fn online_a_retry_is_a_plain_probe_and_shows_nothing() {
    let (host, _) = bench();
    ask(&host, "start", json!({ "onlineIntervalMs": 90_000 }));
    host.advance(1_000);
    let done = ask(&host, "retry", json!({}));
    assert_eq!(done["data"]["state"], "online", "{done}");
    assert!(done["data"]["retry"].is_null());
}

#[test]
fn in_direct_offline_the_probe_still_reaches_jellyfin_and_brings_the_app_back() {
    // Hors ligne, le client Jellyfin sert le « Jellyfin local » : la sonde passait par lui et ne voyait
    // jamais Jellyfin revenir — en direct, l'app restait hors ligne, « Réessayer » compris (K-2).
    use std::cell::Cell;
    use std::rc::Rc;

    use crate::host::testing::path_and_query;
    let host = TestHost::with_direct_session();
    let up = Rc::new(Cell::new(false));
    let read = up.clone();
    host.http.handle(move |request| {
        path_and_query(&request.url).ends_with("/System/Info/Public").then(|| {
            if read.get() {
                Ok(crate::host::testing::json_response(200, r#"{"Id":"jf"}"#))
            } else {
                Err(crate::host::TransportError::Unreachable)
            }
        })
    });
    ask(&host, "start", json!({}));
    for _ in 0..6 {
        host.advance(5_000);
    }
    assert_eq!(view(&host)["state"], "offline-auto");
    up.set(true);
    let done = ask(&host, "retry", json!({}));
    assert_eq!(done["data"]["state"], "online", "{done}");
    assert!(done["data"]["retry"].is_null());
}
