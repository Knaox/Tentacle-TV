//! LE TITRE QUI ATTEND, avec serveur : ce que les états de la salle lui font.

use serde_json::{Value, json};

use super::inbound::receive;
use super::state::WtServer;
use super::tests::{allowed, ask, bench, room};
use crate::host::HttpMethod;
use crate::watch_together::messages::WtServerMessage;

#[test]
fn alone_a_chosen_title_waits_in_the_hall_until_it_is_launched() {
    let mut server = allowed();
    let me_and = |others: &[(&str, bool)], item: Option<&str>, epoch: f64| {
        let mut state = room(epoch, item, &["moi"]);
        let members = state["members"].as_array_mut().unwrap();
        members[0]["online"] = json!(true);
        for (id, watches) in others {
            members.push(json!({ "userId": id, "username": id, "online": true, "inPlayback": watches }));
        }
        state
    };
    let tell = |server: &mut WtServer, state: Value, cause: &str, origin: &str| {
        let message = json!({ "type": "wt:state", "state": state, "cause": cause, "originUserId": origin });
        receive(server, WtServerMessage::parse(&message), "moi")
    };
    tell(&mut server, me_and(&[], None, 1.0), "join", "moi");
    server.program = Some("film".to_owned());
    // Quelqu'un rejoint : rien ne démarre, le titre attend toujours.
    let joined = tell(&mut server, me_and(&[("ami", false)], None, 2.0), "join", "ami");
    assert_eq!((joined.follow, server.program.as_deref()), (None, Some("film")));
    // Lancé : plus rien n'attend.
    tell(
        &mut server,
        me_and(&[("ami", false)], Some("film"), 3.0),
        "setItem",
        "moi",
    );
    assert_eq!(server.program, None);
    // Les deux sortis, l'ami relance le MÊME film : le serveur ne dit que sa présence, on le suit.
    let again = tell(
        &mut server,
        me_and(&[("ami", true)], Some("film"), 4.0),
        "presence",
        "ami",
    );
    let follow = again.follow.expect("le film relancé se suit");
    assert_eq!((follow.item_id.as_str(), follow.first_launch), ("film", false));
    // Une autre salle ne connaît pas ce titre.
    server.program = Some("autre".to_owned());
    let mut other = me_and(&[], None, 1.0);
    other["groupId"] = json!("g2");
    tell(&mut server, other, "join", "moi");
    assert_eq!(server.program, None);
}

#[test]
fn the_server_says_which_title_waits_or_only_that_one_does() {
    let mut server = allowed();
    let state = json!({ "type": "wt:state", "state": room(1.0, None, &["moi", "hote"]), "cause": "join",
        "originUserId": "moi" });
    let tell = |server: &mut WtServer, message: Value| receive(server, WtServerMessage::parse(&message), "moi");
    // Hors d'une salle : rien à retenir.
    assert!(
        !tell(
            &mut server,
            json!({ "type": "wt:program", "itemId": "film", "waits": true })
        )
        .changed
    );
    tell(&mut server, state);
    let told = tell(
        &mut server,
        json!({ "type": "wt:program", "itemId": "film", "waits": true }),
    );
    assert!(told.changed && told.follow.is_none(), "rien ne se lance");
    assert_eq!(
        (server.program.as_deref(), server.program_hidden),
        (Some("film"), false)
    );
    // Pas le droit de le voir : un titre attend, sans nom.
    tell(
        &mut server,
        json!({ "type": "wt:program", "itemId": null, "waits": true }),
    );
    assert_eq!((server.program.as_deref(), server.program_hidden), (None, true));
    tell(
        &mut server,
        json!({ "type": "wt:program", "itemId": null, "waits": false }),
    );
    assert!(!server.program_hidden);
}

#[test]
fn a_server_of_before_is_never_told_the_title_that_waits() {
    let said = |capabilities: &str| {
        let (host, _) = bench();
        let config = format!(r#"{{"version":"1.52.0","capabilities":[{capabilities}]}}"#);
        host.http.json(HttpMethod::Get, "/api/config", 200, &config);
        host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
        ask(&host, "sessionOpen", json!({}));
        ask(&host, "sessionCreate", json!({}));
        host.settle();
        let chosen = ask(&host, "sessionProgram", json!({ "itemId": "autre" }));
        assert_eq!(chosen["status"], "ok", "{chosen}");
        // Dit ou non, le titre attend ici.
        assert_eq!(ask(&host, "sessionView", json!({}))["data"]["waitingItemId"], "autre");
        let socket = host.sockets.last().unwrap_or_else(|| panic!("le canal du serveur"));
        socket.sent_texts().iter().any(|text| text.contains("wt:program"))
    };
    assert!(!said(r#""watchTogether.typing""#));
    assert!(said(r#""watchTogether.program""#));
}
