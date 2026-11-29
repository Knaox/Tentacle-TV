//! Le dernier recours des préférences du compte : Jellyfin refuse de les
//! garder, l'appareil les garde ; Jellyfin les reprend dès qu'il accepte.

use std::cell::Cell;
use std::rc::Rc;

use serde_json::{Value, json};

use super::device_prefs::DEVICE_PREFS_KEY;
use super::prefs::*;
use crate::door::Refusal;
use crate::host::HttpMethod;
use crate::host::testing::{TestHost, json_response, path_and_query};

/// Un Jellyfin qui lit le rangement (vide) mais refuse (403) de l'écrire tant que `refuse` est vrai.
fn jellyfin_refusing_writes(host: &TestHost) -> Rc<Cell<bool>> {
    let refuse = Rc::new(Cell::new(true));
    let switch = refuse.clone();
    host.http.handle(move |request| {
        if !path_and_query(&request.url).starts_with("/DisplayPreferences/tentacle?") {
            return None;
        }
        if request.method == HttpMethod::Post {
            return Some(Ok(json_response(if switch.get() { 403 } else { 204 }, "")));
        }
        Some(Ok(json_response(200, r#"{"Id":"tentacle","CustomPrefs":{}}"#)))
    });
    refuse
}

fn stored(host: &TestHost) -> Option<Value> {
    host.platform
        .item(DEVICE_PREFS_KEY)
        .and_then(|text| serde_json::from_str(&text).ok())
}

#[test]
fn when_jellyfin_refuses_to_keep_them_the_device_keeps_them() {
    let host = TestHost::with_direct_session();
    let refuse = jellyfin_refusing_writes(&host);
    let context = host.context();
    let playback = account_pref_document("playback").expect("un document connu");
    let value = json!({ "autoSkip": true });
    assert_eq!(
        host.block_on(write_pref_document(&context, playback, &value)),
        Ok(value.clone())
    );
    assert_eq!(
        host.block_on(read_pref_document(&context, playback)),
        Ok(Some(value.clone()))
    );
    let kept = stored(&host).expect("gardé sur l'appareil");
    assert_eq!(kept["v"], 1);
    assert_eq!(kept["accounts"].as_object().map(|accounts| accounts.len()), Some(1));
    // Jellyfin accepte de nouveau : l'écriture y va, la copie de l'appareil s'en va.
    refuse.set(false);
    let next = json!({ "autoSkip": false });
    host.block_on(write_pref_document(&context, playback, &next))
        .expect("écrit chez Jellyfin");
    assert_eq!(
        stored(&host).and_then(|kept| kept["accounts"].as_object().map(|a| a.len())),
        Some(0)
    );
}

#[test]
fn a_jellyfin_that_is_down_is_not_a_refusal_nothing_goes_to_the_device() {
    let host = TestHost::with_direct_session();
    host.http.handle(|request| {
        path_and_query(&request.url)
            .starts_with("/DisplayPreferences/tentacle?")
            .then(|| Ok(json_response(500, "")))
    });
    let context = host.context();
    let playback = account_pref_document("playback").expect("un document connu");
    assert_eq!(
        host.block_on(write_pref_document(&context, playback, &json!({}))),
        Err(Refusal("jellyfin_error"))
    );
    assert_eq!(stored(&host), None);
}

#[test]
fn a_server_before_the_hints_route_has_nothing_dismissed_and_keeps_nothing() {
    let host = TestHost::with_server_session();
    host.http.json(HttpMethod::Get, "/api/preferences/hints", 404, "{}");
    let context = host.context();
    let hints = host
        .block_on(super::prefs_hints::account_hints(&context))
        .expect("une réponse");
    assert!(hints.dismissed.is_empty() && hints.marks.is_empty() && hints.known.is_empty());
}
