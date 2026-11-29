//! L'EFFET EN DIRECT D'UN GESTE DU COMPTE — « vu », favori, Ma liste posés
//! depuis CET appareil : les rangées dont l'APPARTENANCE en dépend se relisent
//! tout de suite, sans attendre que Jellyfin (ou le serveur Tentacle) le
//! redise par sa socket.
//!
//! Le pendant de `invalidateAllMediaQueries` (api-client, `cacheUtils.ts`) :
//! le marqueur d'une carte suit déjà le geste en vol (`cards::hold_pending`),
//! mais il ne sait pas retirer un titre d'une liste ni l'y remettre — « vu »
//! dans « Reprendre » laissait la carte, « Prochains épisodes » restait sur
//! l'épisode d'avant (`WATCH_COMPOSED_PREFIXES`). Ces rangées-là se relisent.

use super::relay::carousel_query_keys;
use super::runtime::LiveState;
use crate::context::CoreContext;
use crate::door::Event;
use crate::library::LibraryEvent;
use crate::library::remote::account::UserDataToggle;

/// Les rangées (`CarouselId`) qu'une bascule réussie fait relire : « vu »
/// change « Reprendre », « Prochains épisodes » (`continue_watching`) et
/// « Déjà visionné » ; le favori et Ma liste, leur rangée.
pub fn toggle_carousels(toggle: UserDataToggle) -> &'static [&'static str] {
    match toggle {
        UserDataToggle::Played => &["continue_watching", "watched"],
        UserDataToggle::Favorite => &["favorites"],
        UserDataToggle::Watchlist => &["watchlist"],
    }
}

/// Dit aux clients les rangées qu'un geste abouti a changées. L'écho que
/// Jellyfin enverra par la socket du compte (`UserDataChanged`) tombe alors
/// dans la fenêtre des doublons du relais : la rangée ne se relit qu'une fois.
pub fn tell_gesture(context: &CoreContext, user_id: &str, toggle: UserDataToggle) {
    let carousels = toggle_carousels(toggle);
    let now = context.now_ms();
    context.with_state(|live: &mut LiveState| live.note_user_data(user_id, now));
    context.events.emit(&Event::Library(LibraryEvent::HomeUpdate {
        user_id: Some(user_id.to_owned()),
        query_keys: carousels
            .iter()
            .flat_map(|carousel| carousel_query_keys(carousel))
            .collect(),
        carousels: carousels.iter().map(|carousel| (*carousel).to_owned()).collect(),
    }));
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use serde_json::{Value, json};

    use super::*;
    use crate::host::HttpMethod;
    use crate::host::testing::{TEST_USER_ID, TestHost, json_response};
    use crate::library::remote::cards_door::HomeRowKind;

    fn ask(host: &TestHost, intent: Value) -> Value {
        let mut intent = intent;
        intent["domain"] = json!("library");
        host.ask(intent)
    }

    fn home_updates(host: &TestHost, intent: Value) -> Vec<Value> {
        let heard: Rc<RefCell<Vec<Value>>> = Rc::default();
        let sink = heard.clone();
        host.core()
            .subscribe(move |event| sink.borrow_mut().push(serde_json::from_str(event).unwrap()));
        ask(host, intent);
        heard
            .borrow()
            .iter()
            .filter(|event| event["type"] == "homeUpdate")
            .cloned()
            .collect()
    }

    #[test]
    fn a_watched_title_makes_resume_next_up_and_watched_rows_read_again() {
        let host = TestHost::with_direct_session();
        host.http.handle(|request| {
            (request.method == HttpMethod::Post).then(|| Ok(json_response(200, r#"{"Played":true}"#)))
        });
        let updates = home_updates(
            &host,
            json!({ "type": "setUserData", "toggle": "played", "itemId": "m", "on": true }),
        );
        assert_eq!(
            updates,
            [
                json!({ "domain": "library", "type": "homeUpdate", "userId": TEST_USER_ID,
                "carousels": ["continue_watching", "watched"],
                "queryKeys": [["resume-items"], ["next-up"], ["watched-items"]] })
            ]
        );
        let keys: Vec<Vec<String>> = serde_json::from_value(updates[0]["queryKeys"].clone()).unwrap();
        for (row, refreshed) in [
            (HomeRowKind::Resume, true),
            (HomeRowKind::NextUp, true),
            (HomeRowKind::Watched, true),
            (HomeRowKind::Favorites, false),
            (HomeRowKind::Latest, false),
        ] {
            assert_eq!(row.refreshed_by(&keys), refreshed, "{row:?}");
        }
    }

    #[test]
    fn a_refused_gesture_changes_no_row() {
        let host = TestHost::with_direct_session();
        host.http.json(
            HttpMethod::Post,
            &format!("/Users/{TEST_USER_ID}/PlayedItems/m"),
            403,
            "{}",
        );
        let updates = home_updates(
            &host,
            json!({ "type": "setUserData", "toggle": "played", "itemId": "m", "on": true }),
        );
        assert!(updates.is_empty());
    }

    #[test]
    fn favorites_and_watchlist_read_their_own_row_again() {
        assert_eq!(toggle_carousels(UserDataToggle::Favorite), ["favorites"]);
        assert_eq!(toggle_carousels(UserDataToggle::Watchlist), ["watchlist"]);
        let keys = vec![vec!["watchlist".to_owned()], vec!["watchlist-series-ids".to_owned()]];
        assert!(HomeRowKind::Watchlist.refreshed_by(&keys));
        assert!(!HomeRowKind::Favorites.refreshed_by(&keys));
    }
}
