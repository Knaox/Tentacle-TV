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
//!
//! Une lecture de cet appareil arrêtée et prise par Jellyfin (`tell_stop`) fait de même pour
//! « Reprendre » : c'est le rapporteur du suivi qui le dit.

use super::relay::carousel_query_keys;
use super::runtime::LiveState;
use crate::context::CoreContext;
use crate::door::Event;
use crate::library::LibraryEvent;
use crate::library::remote::account::{UserDataToggle, UserList};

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

/// Les rangées qu'une lecture arrêtée change : « Reprendre » et « Prochains épisodes »
/// (`continue_watching`), « Déjà visionné » quand elle est allée au bout.
pub const STOP_CAROUSELS: [&str; 2] = ["continue_watching", "watched"];

/// Dit aux clients les rangées qu'un geste abouti a changées. L'écho que
/// Jellyfin enverra par la socket du compte (`UserDataChanged`) tombe alors
/// dans la fenêtre des doublons du relais : la rangée ne se relit qu'une fois.
pub fn tell_gesture(context: &CoreContext, user_id: &str, toggle: UserDataToggle) {
    tell(context, user_id, toggle_carousels(toggle));
}

/// Une lecture de CET appareil vient de s'arrêter et Jellyfin a PRIS l'arrêt : « Reprendre » se
/// relit maintenant, après lui (retours du 06/12). L'accueil qui revient du lecteur relit EN MÊME
/// TEMPS que l'arrêt part, et peut lire l'état d'avant ; la socket du compte (direct) ou le
/// `home:update` du serveur (retenu jusqu'à 5 s après les progressions) le rattrapaient, ou non.
/// Le pendant de `useWatchStopInvalidation` du web, qui attend l'arrêt avant de relire.
///
/// L'écho de Jellyfin (`UserDataChanged`, ~0,6 s après) n'est PAS tenu pour un doublon : l'accueil
/// qui revient du lecteur peut naître après cette annonce, d'un cache de moins de 30 s qui ne relit
/// rien — l'écho est alors ce qui le rattrape (une relecture de trop, sinon).
pub fn tell_stop(context: &CoreContext) {
    if let Some(user_id) = context.session.user_id() {
        announce(context, &user_id, &STOP_CAROUSELS);
    }
}

/// Ce qu'une liste montre vient de changer sans que Jellyfin en sache rien (un titre à la demande, son nom trouvé).
pub fn tell_list(context: &CoreContext, list: UserList) {
    if let Some(user_id) = context.session.user_id() {
        let toggle = match list {
            UserList::Watchlist => UserDataToggle::Watchlist,
            UserList::Favorites => UserDataToggle::Favorite,
        };
        announce(context, &user_id, toggle_carousels(toggle));
    }
}

fn tell(context: &CoreContext, user_id: &str, carousels: &[&str]) {
    let now = context.now_ms();
    context.with_state(|live: &mut LiveState| live.note_user_data(user_id, now));
    announce(context, user_id, carousels);
}

fn announce(context: &CoreContext, user_id: &str, carousels: &[&str]) {
    let update = Event::Library(LibraryEvent::HomeUpdate {
        user_id: Some(user_id.to_owned()),
        query_keys: carousels
            .iter()
            .flat_map(|carousel| carousel_query_keys(carousel))
            .collect(),
        carousels: carousels.iter().map(|carousel| (*carousel).to_owned()).collect(),
    });
    // Un geste d'ici : l'écho que le serveur en renverra ne périmera rien (`freshness::stale`).
    crate::freshness::stale::by_gesture(context, || context.events.emit(&update));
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
