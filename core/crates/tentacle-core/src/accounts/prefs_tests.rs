//! La mécanique des préférences du compte, dans les deux modes : un faux
//! Jellyfin qui garde ce qu'on lui écrit, et un serveur Tentacle de doublure.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use super::direct::read_account_pref;
use super::prefs::*;
use crate::door::Refusal;
use crate::host::HttpMethod;
use crate::host::testing::{TEST_USER_ID, TestHost, json_response, path_and_query};

/// Un Jellyfin dont le rangement des préférences garde ce qu'on lui écrit.
pub fn jellyfin_with_drawer(host: &TestHost) -> Rc<RefCell<Value>> {
    let drawer = Rc::new(RefCell::new(
        json!({ "Id": "x", "SortBy": "SortName", "CustomPrefs": { "skipForwardLength": "30000" }, "Client": "tentacle" }),
    ));
    let kept = drawer.clone();
    host.http.handle(move |request| {
        if !path_and_query(&request.url).starts_with("/DisplayPreferences/tentacle?") {
            return None;
        }
        if request.method == HttpMethod::Post {
            let body = request
                .body
                .as_deref()
                .and_then(|bytes| serde_json::from_slice(bytes).ok())?;
            *kept.borrow_mut() = body;
            return Some(Ok(json_response(204, "")));
        }
        Some(Ok(json_response(200, &kept.borrow().to_string())))
    });
    drawer
}

const ORDER: PrefDocument = PrefDocument {
    name: "octave.order",
    server_path: "/api/music/preferences/order",
};

#[test]
fn in_direct_mode_a_document_lives_in_the_jellyfin_drawer_of_the_user() {
    let host = TestHost::with_direct_session();
    let drawer = jellyfin_with_drawer(&host);
    let context = host.context();
    assert_eq!(host.block_on(read_pref_document(&context, &ORDER)), Ok(None));
    let order = json!({ "by": "title", "desc": true });
    assert_eq!(
        host.block_on(write_pref_document(&context, &ORDER, &order)),
        Ok(order.clone())
    );
    assert_eq!(
        host.block_on(read_pref_document(&context, &ORDER)),
        Ok(Some(order.clone()))
    );
    // Rangé au nom de l'utilisateur, dans NOTRE rangement ; ce que Jellyfin portait reste.
    let request = host.http.last().expect("une requête");
    assert_eq!(
        path_and_query(&request.url),
        format!("/DisplayPreferences/tentacle?userId={TEST_USER_ID}&client=tentacle")
    );
    assert_eq!(drawer.borrow()["CustomPrefs"]["skipForwardLength"], "30000");
    assert_eq!(read_account_pref(&drawer.borrow(), "octave.order"), Some(order));
    // Un autre document ne l'écrase pas ; le retirer n'emporte que lui.
    let home = account_pref_document("home-layout").expect("un document connu");
    host.block_on(write_pref_document(&context, home, &json!(["resume", "latest"])))
        .expect("écrit");
    host.block_on(clear_pref_document(&context, &ORDER)).expect("retiré");
    assert_eq!(host.block_on(read_pref_document(&context, &ORDER)), Ok(None));
    assert_eq!(
        host.block_on(read_pref_document(&context, home)),
        Ok(Some(json!(["resume", "latest"])))
    );
}

#[test]
fn with_a_server_the_document_is_its_route_as_today() {
    let host = TestHost::with_server_session();
    host.http.json(
        HttpMethod::Get,
        "/api/preferences/reco",
        200,
        r#"{"enabled":true,"trendingNow":true}"#,
    );
    host.http.json(
        HttpMethod::Put,
        "/api/preferences/reco",
        200,
        r#"{"enabled":false,"trendingNow":true}"#,
    );
    let context = host.context();
    let reco = account_pref_document("reco").expect("un document connu");
    assert_eq!(
        host.block_on(read_pref_document(&context, reco)),
        Ok(Some(json!({ "enabled": true, "trendingNow": true })))
    );
    // Le serveur valide et complète : c'est SA réponse qui est rendue.
    let written = host.block_on(write_pref_document(&context, reco, &json!({ "enabled": false })));
    assert_eq!(written, Ok(json!({ "enabled": false, "trendingNow": true })));
    let request = host.http.last().expect("une requête");
    assert_eq!(
        (request.method, path_and_query(&request.url)),
        (HttpMethod::Put, "/api/preferences/reco")
    );
    assert_eq!(request.body.as_deref(), Some(br#"{"enabled":false}"#.as_slice()));
    assert_eq!(
        host.block_on(clear_pref_document(&context, reco)),
        Err(Refusal(REFUSAL_PREF_CLEAR_UNSUPPORTED))
    );
    // Aucune requête à Jellyfin pour une préférence : le serveur les garde.
    assert!(host.http.urls().iter().all(|url| !url.contains("DisplayPreferences")));
}

#[test]
fn hints_read_and_write_the_same_in_both_modes() {
    // En direct : chez Jellyfin, avec la règle de la route du serveur.
    let direct = TestHost::with_direct_session();
    jellyfin_with_drawer(&direct);
    let set = direct.ask(
        json!({ "domain": "accounts", "type": "setHint", "hint": "serverUpdate", "dismissed": true, "mark": "1.40.0" }),
    );
    assert_eq!(set["data"]["dismissed"], json!(["serverUpdate"]));
    let read = direct.ask(json!({ "domain": "accounts", "type": "hints" }));
    assert_eq!((&read["status"], &read["type"]), (&json!("ok"), &json!("hints")));
    assert_eq!(read["data"]["marks"], json!({ "serverUpdate": "1.40.0" }));
    assert_eq!(read["data"]["known"].as_array().map(Vec::len), Some(11));
    let restored =
        direct.ask(json!({ "domain": "accounts", "type": "setHint", "hint": "serverUpdate", "dismissed": false }));
    assert_eq!(restored["data"]["dismissed"], json!([]));

    // Avec un serveur : sa route, son corps, sa réponse — la même forme rendue.
    let server = TestHost::with_server_session();
    server.http.json(
        HttpMethod::Get,
        "/api/preferences/hints",
        200,
        r#"{"dismissed":["familyPin"],"known":["familyPin","trailerHelp"]}"#,
    );
    server.http.json(
        HttpMethod::Put,
        "/api/preferences/hints/trailerHelp",
        200,
        r#"{"dismissed":["trailerHelp","familyPin"],"marks":{},"known":["trailerHelp","familyPin"]}"#,
    );
    let read = server.ask(json!({ "domain": "accounts", "type": "hints" }));
    assert_eq!(
        read["data"],
        json!({ "dismissed": ["familyPin"], "marks": {}, "known": ["trailerHelp", "familyPin"] })
    );
    let set = server.ask(json!({ "domain": "accounts", "type": "setHint", "hint": "trailerHelp", "dismissed": true }));
    assert_eq!(set["data"]["dismissed"], json!(["trailerHelp", "familyPin"]));
    assert_eq!(
        server.http.last().and_then(|request| request.body),
        Some(br#"{"dismissed":true}"#.to_vec())
    );

    // Un rappel inconnu est refusé dans les deux modes, sans rien demander au réseau.
    for host in [&direct, &server] {
        let before = host.http.requests().len();
        let refused =
            host.ask(json!({ "domain": "accounts", "type": "setHint", "hint": "inconnu", "dismissed": true }));
        assert_eq!(refused, json!({ "status": "refused", "code": "accounts_hint_unknown" }));
        assert_eq!(host.http.requests().len(), before);
    }
}

#[test]
fn documents_answer_through_the_door_and_need_a_session() {
    let host = TestHost::with_direct_session();
    jellyfin_with_drawer(&host);
    let written = host.ask(
        json!({ "domain": "accounts", "type": "prefWrite", "document": "reco", "value": { "personalized": false } }),
    );
    assert_eq!(written["data"], json!({ "value": { "personalized": false } }));
    let read = host.ask(json!({ "domain": "accounts", "type": "prefRead", "document": "reco" }));
    assert_eq!(read["data"], json!({ "value": { "personalized": false } }));
    let unknown = host.ask(json!({ "domain": "accounts", "type": "prefRead", "document": "autre" }));
    assert_eq!(
        unknown,
        json!({ "status": "refused", "code": "accounts_pref_document_unknown" })
    );
    let nobody = TestHost::new().ask(json!({ "domain": "accounts", "type": "prefRead", "document": "reco" }));
    assert_eq!(nobody, json!({ "status": "refused", "code": "no_session" }));
}

#[test]
fn writes_to_the_drawer_take_turns() {
    use super::prefs_lock::pref_write_turn;

    let host = TestHost::with_direct_session();
    let journal = Rc::new(RefCell::new(Vec::new()));
    // Deux écritures lancées au même instant, chacune lente (lire, puis réécrire) :
    // sans tour de rôle, la seconde commencerait avant que la première ait fini.
    for name in ["accueil", "octave"] {
        let (context, journal) = (host.context(), journal.clone());
        host.spawn(async move {
            let _turn = pref_write_turn(&context).await;
            journal.borrow_mut().push(format!("{name} commence"));
            context.timers.wait(50).await;
            journal.borrow_mut().push(format!("{name} finit"));
        });
    }
    host.advance(200);
    assert_eq!(
        *journal.borrow(),
        ["accueil commence", "accueil finit", "octave commence", "octave finit"]
    );

    // Une attente abandonnée ne bloque personne, et le tour se rend même sur un refus.
    let context = host.context();
    let held = host.block_on(pref_write_turn(&context));
    let abandoned = host.spawn({
        let context = host.context();
        async move {
            let _turn = pref_write_turn(&context).await;
        }
    });
    host.settle();
    abandoned.cancel();
    drop(held);
    let _again = host.block_on(pref_write_turn(&context));
}

#[test]
fn two_documents_written_together_are_both_kept() {
    let host = TestHost::with_direct_session();
    let drawer = jellyfin_with_drawer(&host);
    let home = *account_pref_document("home-layout").expect("un document connu");
    for (document, value) in [(home, json!(["resume"])), (ORDER, json!({ "by": "title" }))] {
        let context = host.context();
        host.spawn(async move {
            write_pref_document(&context, &document, &value).await.expect("écrit");
        });
    }
    host.settle();
    assert_eq!(
        read_account_pref(&drawer.borrow(), "home-layout"),
        Some(json!(["resume"]))
    );
    assert_eq!(
        read_account_pref(&drawer.borrow(), "octave.order"),
        Some(json!({ "by": "title" }))
    );
}
