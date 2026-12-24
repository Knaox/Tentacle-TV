//! LE TITRE QUI ATTEND, avec serveur : ce que les états de la salle lui font.

use serde_json::{Value, json};

use super::inbound::receive;
use super::state::WtServer;
use super::tests::{allowed, room};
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
