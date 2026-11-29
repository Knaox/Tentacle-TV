//! Transcrits de `rightsModel.test.ts` (gelé), plus la porte.

use serde_json::{Value, json};

use super::summary::{
    group_summary, has_parental_restriction, locked_for_self, needs_confirmation, rating_name, refusal_key,
};
use crate::accounts::user_rights::UserRightsRating;
use crate::host::HttpMethod;
use crate::host::testing::TestHost;

fn plain() -> Value {
    json!({
        "isAdministrator": false, "isDisabled": false, "enableRemoteAccess": true, "maxActiveSessions": 0,
        "loginAttemptsBeforeLockout": -1, "enableAllFolders": true, "enabledFolders": [], "maxParentalRating": null,
        "maxParentalSubRating": null, "blockUnratedItems": [], "blockedTags": [], "allowedTags": [],
        "accessSchedules": [], "enableMediaPlayback": true, "enableAudioPlaybackTranscoding": true,
        "enableVideoPlaybackTranscoding": true, "enablePlaybackRemuxing": true, "forceRemoteSourceTranscoding": false,
        "remoteClientBitrateLimit": 0, "syncPlayAccess": "CreateAndJoinGroups", "enableContentDownloading": true,
        "enableMediaConversion": false, "enableContentDeletion": false, "enableContentDeletionFromFolders": [],
        "enablePublicSharing": true
    })
}

fn with(changes: Value) -> Value {
    let mut rights = plain();
    for (key, value) in changes.as_object().unwrap() {
        rights[key] = value.clone();
    }
    rights
}

fn keys(group: &str, rights: &Value, rating: Option<&str>) -> Vec<String> {
    group_summary(group, rights, 4, rating)
        .into_iter()
        .map(|p| p.key)
        .collect()
}

#[test]
fn le_resume_du_compte_dit_desactive_en_tete() {
    assert_eq!(keys("account", &plain(), None), ["summary.standard"]);
    let locked = with(json!({ "isDisabled": true, "isAdministrator": true, "enableRemoteAccess": false }));
    assert_eq!(
        keys("account", &locked, None),
        ["summary.disabled", "summary.admin", "summary.localOnly"]
    );
}

#[test]
fn les_bibliotheques_permises_sur_le_total() {
    let some = with(json!({ "enableAllFolders": false, "enabledFolders": ["a"] }));
    let parts = group_summary("libraries", &some, 4, None);
    assert_eq!(parts[0].key, "summary.someLibraries");
    assert_eq!(
        parts[0].values,
        [("count".into(), "1".into()), ("total".into(), "4".into())]
    );
}

#[test]
fn la_note_maximale_puis_ce_qui_est_bloque() {
    assert_eq!(keys("parental", &plain(), None), ["summary.noParental"]);
    let kid = with(json!({ "maxParentalRating": 10, "blockedTags": ["horreur"],
        "accessSchedules": [{ "dayOfWeek": "Everyday", "startHour": 8, "endHour": 20 }] }));
    let named = group_summary("parental", &kid, 4, Some("FR-10"));
    assert_eq!(named[0].values, [("rating".into(), "FR-10".into())]);
    assert_eq!(
        keys("parental", &kid, None),
        ["summary.ratingMaxScore", "summary.blockedTags", "summary.schedules"]
    );
    let never = with(json!({ "accessSchedules": [{ "dayOfWeek": "Sunday", "startHour": 24, "endHour": 24 }] }));
    assert_eq!(keys("parental", &never, None), ["summary.scheduleNever"]);
}

#[test]
fn la_lecture_interdite_d_abord_et_le_debit_en_mbits() {
    let off = with(json!({ "enableMediaPlayback": false, "remoteClientBitrateLimit": 4_000_000 }));
    assert_eq!(keys("playback", &off, None), ["summary.noPlayback"]);
    let capped = group_summary(
        "playback",
        &with(json!({ "remoteClientBitrateLimit": 4_500_000 })),
        4,
        None,
    );
    assert_eq!(capped[0].values, [("mbps".into(), "4.5".into())]);
    assert_eq!(
        keys("playback", &with(json!({ "syncPlayAccess": "None" })), None),
        ["summary.noSyncPlay"]
    );
    assert_eq!(
        keys("playback", &with(json!({ "syncPlayAccess": "JoinGroups" })), None),
        ["summary.syncPlayJoinOnly"]
    );
}

#[test]
fn hors_ligne_et_gestion() {
    assert_eq!(keys("offline", &plain(), None), ["summary.download"]);
    let management = group_summary("management", &plain(), 4, None);
    assert_eq!(management[0].values, [("count".into(), "1".into())]);
}

#[test]
fn les_garde_fous_de_la_fiche() {
    assert!(!has_parental_restriction(&plain()));
    assert!(has_parental_restriction(&with(json!({ "allowedTags": ["enfants"] }))));
    assert!(has_parental_restriction(&with(
        json!({ "blockUnratedItems": ["Movie"] })
    )));
    let admin = with(json!({ "isAdministrator": true }));
    assert!(locked_for_self("isAdministrator", true, &admin));
    assert!(locked_for_self("isDisabled", true, &admin));
    assert!(!locked_for_self("isAdministrator", false, &admin));
    assert!(!locked_for_self("enableRemoteAccess", true, &admin));
    assert!(needs_confirmation("isAdministrator", &json!(true)));
    assert!(needs_confirmation("isDisabled", &json!(true)));
    assert!(!needs_confirmation("isDisabled", &json!(false)));
    assert!(!needs_confirmation("enableRemoteAccess", &json!(true)));
    assert_eq!(refusal_key(Some("last_admin"), &[]), "refusal.last_admin");
    assert_eq!(refusal_key(None, &[]), "refusal.unknown");
    assert_eq!(
        refusal_key(Some("self_lockout"), &["isDisabled".into()]),
        "refusal.self_lockout"
    );
    assert_eq!(
        refusal_key(Some("self_lockout"), &["accessSchedules".into()]),
        "refusal.self_lockout_schedule"
    );
}

#[test]
fn le_nom_de_la_note_comme_jellyfin_l_ecrit() {
    let rating = |name: &str, score: f64| UserRightsRating {
        name: name.into(),
        score,
        sub_score: None,
    };
    let table = [
        rating("TV-14", 14.0),
        rating("PG-13", 14.0),
        rating("12", 14.0),
        rating("U", 0.0),
    ];
    assert_eq!(rating_name(&table, Some(14.0), None).as_deref(), Some("TV-14/PG-13 +1"));
    assert_eq!(rating_name(&table, Some(0.0), None).as_deref(), Some("U"));
    assert_eq!(rating_name(&table, Some(7.0), None), None);
    assert_eq!(rating_name(&table, None, None), None);
}

#[test]
fn la_fiche_relit_les_droits_et_dit_un_refus_en_mots() {
    let host = TestHost::with_server_session();
    let reply = host.ask(json!({ "domain": "admin", "type": "userSheet", "userId": "u1" }));
    assert_eq!(
        reply["data"]["supported"], false,
        "serveur muet : la fiche se tait — {reply}"
    );
    host.http
        .json(HttpMethod::Get, "/api/config", 200, r#"{"version":"1.50.0"}"#);
    host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    host.http.json(
        HttpMethod::Get,
        "/api/admin/users/u1/rights",
        200,
        &json!({ "userId": "u1", "rights": plain() }).to_string(),
    );
    host.http.json(
        HttpMethod::Get,
        "/api/admin/users/rights/options",
        200,
        r#"{"libraries":[{"id":"l","name":"Films","collectionType":"movies"}],"parentalRatings":[],"unratedItemTypes":[],"knownTags":["noël"]}"#,
    );
    let reply = host.ask(json!({ "domain": "admin", "type": "userSheet", "userId": "u1" }));
    let sheet = &reply["data"];
    assert_eq!(sheet["groups"][0]["id"], "account", "{reply}");
    assert_eq!(sheet["libraries"][0]["name"], "Films");
    // Ce que les rubriques déroulées lisent : le type de la bibliothèque, les étiquettes connues.
    assert_eq!(sheet["libraries"][0]["collectionType"], "movies");
    assert_eq!(sheet["knownTags"], json!(["noël"]));
    // Un serveur 1.50 garde les droits de la Famille et « Accès à Octave » : leurs rubriques paraissent.
    assert_eq!(sheet["familyRights"], true, "{reply}");
    assert_eq!(sheet["guestRequestsAdmin"], true);
    assert_eq!(sheet["octaveRights"], true);
    assert_eq!(sheet["rights"]["enablePublicSharing"], true);

    host.http.json(
        HttpMethod::Patch,
        "/api/admin/users/u1/rights",
        409,
        r#"{"error":"last_admin","fields":["isAdministrator"]}"#,
    );
    let refused = host.ask(json!({ "domain": "admin", "type": "userRightsWrite", "userId": "u1",
        "patch": { "isAdministrator": false } }));
    assert_eq!(refused["data"]["refusal"]["key"], "refusal.last_admin", "{refused}");
    assert_eq!(refused["data"]["refusal"]["fields"], json!(["isAdministrator"]));
}
