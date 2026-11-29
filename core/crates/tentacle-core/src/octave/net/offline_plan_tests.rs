//! Le PLAN de la musique gardée hors ligne, en direct : le droit du compte
//! chez Jellyfin d'abord, puis l'original de chaque titre qu'il voit.

use serde_json::json;

use super::tests::{music, ok, param};
use crate::host::testing::{TestHost, path_and_query};

const TRACK: &str = "d1d1d1d1d1d1d1d1d1d1d1d1d1d1d1d1";
const HIDDEN: &str = "e2e2e2e2e2e2e2e2e2e2e2e2e2e2e2e2";

fn jellyfin(host: &TestHost, may_keep: bool) {
    host.http.handle(move |request| {
        let path = path_and_query(&request.url);
        if path.starts_with("/Users/Me") {
            return ok(json!({ "Id": "u", "Policy": { "EnableContentDownloading": may_keep } }));
        }
        if path.starts_with("/Items?") && param(request, "Ids").is_some() {
            // Jellyfin ne rend que ce que le compte voit : le titre caché n'y est pas.
            return ok(json!({ "Items": [{ "Id": TRACK, "Type": "Audio", "Name": "Ouverture",
                "MediaSources": [{ "Container": "flac", "Size": 31_415_926, "MediaStreams": [{ "Type": "Audio", "Codec": "flac" }] }] }] }));
        }
        None
    });
}

#[test]
fn in_direct_mode_a_kept_track_is_its_jellyfin_original_with_its_exact_size() {
    let host = TestHost::with_direct_session();
    jellyfin(&host, true);
    let plan = music(
        &host,
        json!({ "call": "offlinePlan", "ids": [TRACK.to_uppercase(), HIDDEN, TRACK, "pas-un-identifiant"] }),
    );
    assert_eq!(
        plan["data"],
        json!({
            "tracks": [{ "id": TRACK, "variant": "original", "preset": null, "path": format!("/Items/{TRACK}/Download"),
                "container": "flac", "expectedSize": 31_415_926, "estimatedSize": 31_415_926 }],
            "refused": [HIDDEN, "pasunidentifiant"],
        }),
        "un identifiant en double ne compte qu'une fois ; ce que le compte ne voit pas est refusé"
    );
    let asked = host.http.last().unwrap();
    assert_eq!(
        param(&asked, "Ids").as_deref(),
        Some(format!("{TRACK},{HIDDEN}").as_str())
    );
}

#[test]
fn in_direct_mode_an_account_without_the_right_to_keep_has_no_offline_music() {
    let host = TestHost::with_direct_session();
    jellyfin(&host, false);
    let refused = music(&host, json!({ "call": "offlinePlan", "ids": [TRACK] }));
    assert_eq!(refused["code"], "octave_not_found");
    assert_eq!(
        music(&host, json!({ "call": "offlinePlan", "ids": [] }))["code"],
        "octave_invalid_input"
    );
}
