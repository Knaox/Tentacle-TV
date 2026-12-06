//! « Reprendre » après une lecture de CET appareil (retours du 06/12) : une fois l'arrêt PRIS par
//! Jellyfin, les rangées qui en dépendent se relisent — dans les deux modes, sans attendre la socket
//! du compte ni le `home:update` du serveur (retenu jusqu'à 5 s après les progressions). L'accueil
//! qui revient du lecteur relit en même temps que l'arrêt part : sa lecture peut porter l'état
//! d'avant, et rien d'autre ne la corrigeait à coup sûr.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use super::door_net_testing::{Mode, both_modes};
use crate::host::HttpMethod;

fn film() -> Value {
    json!({
        "itemId": "film", "mediaSourceId": "source", "isDirectPlay": true, "playSessionId": "session-1",
        "audioStreamIndex": 1, "subtitleStreamIndex": null,
    })
}

/// Les `homeUpdate` dits pendant `act`, chacun avec le nombre de requêtes parties avant lui.
fn home_updates(mode: &Mode, act: impl FnOnce()) -> Vec<(Value, usize)> {
    let heard: Rc<RefCell<Vec<(Value, usize)>>> = Rc::default();
    let (sink, http) = (heard.clone(), mode.host.http.clone());
    mode.host.core().subscribe(move |event| {
        let event: Value = serde_json::from_str(event).unwrap();
        if event["type"] == "homeUpdate" {
            sink.borrow_mut().push((event, http.requests().len()));
        }
    });
    act();
    heard.take()
}

#[test]
fn a_stop_taken_by_jellyfin_makes_resume_read_again_after_it() {
    for mode in both_modes() {
        mode.accept_reports();
        let started = mode.ask(json!({ "type": "reportStart", "playback": film(), "initialPositionSeconds": 30 }));
        assert_eq!(started["taken"], true, "{}", mode.name);
        let updates = home_updates(&mode, || {
            let stopped = mode.ask(json!({ "type": "reportStop" }));
            assert_eq!(stopped, json!({ "reported": true, "taken": true }), "{}", mode.name);
        });
        assert_eq!(updates.len(), 1, "{} : {updates:?}", mode.name);
        let (update, sent_before) = &updates[0];
        assert_eq!(
            update,
            &json!({ "domain": "library", "type": "homeUpdate", "userId": crate::host::testing::TEST_USER_ID,
                "carousels": ["continue_watching", "watched"],
                "queryKeys": [["resume-items"], ["next-up"], ["watched-items"]] }),
            "{}",
            mode.name
        );
        // APRÈS l'arrêt : la requête `Stopped` était déjà partie (et revenue) quand les rangées l'apprennent.
        let lines = mode.sent_lines();
        let stop_at = lines
            .iter()
            .position(|line| line.ends_with("/Sessions/Playing/Stopped"));
        assert!(stop_at.is_some_and(|at| at < *sent_before), "{} : {lines:?}", mode.name);
    }
}

#[test]
fn a_refused_stop_or_no_playback_changes_no_row() {
    for mode in both_modes() {
        // Jamais commencée : rien n'est rapporté, rien ne se relit.
        let updates = home_updates(&mode, || {
            mode.ask(json!({ "type": "reportStop" }));
        });
        assert!(updates.is_empty(), "{} : {updates:?}", mode.name);
        // Commencée, mais Jellyfin refuse l'arrêt (la file le rejouera) : la rangée n'a rien de neuf.
        mode.answer(HttpMethod::Post, "/Sessions/Playing", 204, "");
        mode.answer(HttpMethod::Delete, "/Videos/ActiveEncodings", 204, "");
        mode.answer(HttpMethod::Post, "/Sessions/Playing/Stopped", 500, "{}");
        mode.ask(json!({ "type": "reportStart", "playback": film(), "initialPositionSeconds": 0 }));
        let updates = home_updates(&mode, || {
            let stopped = mode.ask(json!({ "type": "reportStop" }));
            assert_eq!(stopped["taken"], false, "{}", mode.name);
        });
        assert!(updates.is_empty(), "{} : {updates:?}", mode.name);
    }
}

#[test]
fn a_new_title_in_the_middle_stops_the_previous_one_and_resume_follows() {
    for mode in both_modes() {
        mode.accept_reports();
        mode.ask(json!({ "type": "reportStart", "playback": film(), "initialPositionSeconds": 10 }));
        // L'épisode suivant enchaîné : l'arrêt de l'ancien titre, pris, fait relire « Reprendre ».
        let next = json!({ "itemId": "episode-2", "mediaSourceId": "source-2", "isDirectPlay": true,
            "playSessionId": "session-2", "audioStreamIndex": 1, "subtitleStreamIndex": null });
        let updates = home_updates(&mode, || {
            let described = mode.ask(json!({ "type": "reportPlayback", "playback": next }));
            assert_eq!(described["previousStop"]["taken"], true, "{} : {described}", mode.name);
        });
        assert_eq!(updates.len(), 1, "{} : {updates:?}", mode.name);
    }
}
