//! Les cartes de titres connus par leur identifiant (`cardsByIds`), PAR LA PORTE.

use serde_json::json;

use super::cards_tests::jellyfin;
use super::tests::ask;
use crate::host::testing::TestHost;

#[test]
fn titles_known_by_their_ids_become_cards_in_the_asked_order() {
    let host = TestHost::with_direct_session();
    jellyfin(&host);
    let reply = ask(&host, json!({ "type": "cardsByIds", "ids": ["B", "Z", "A"] }));
    let ids: Vec<&str> = reply["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|card| card["item"]["Id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["B", "A"], "un identifiant inconnu n'a pas de carte : {reply}");
    assert_eq!(reply["data"][1]["markers"]["statuses"], json!(["watchlist"]));
    let none = ask(&host, json!({ "type": "cardsByIds", "ids": [] }));
    assert_eq!(none["data"], json!([]));
}
