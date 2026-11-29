//! La photo de session hors ligne et les réglages de la base locale, par la
//! porte : écrits puis relus, sous les clés que les appareils ont déjà.

use serde_json::json;

use super::kit::{Bench, PROFILE, enter_profile, final_path, kept, leave_profile, source};
use crate::host::testing::TEST_USER_ID;
use crate::offline::engine::files::FileStore;

const THIRTY_DAYS_MS: i64 = 30 * 24 * 60 * 60 * 1_000;

#[test]
fn a_store_intent_before_the_opening_is_refused() {
    let bench = Bench::direct();
    let refused = json!({ "status": "refused", "code": "offline_closed" });
    let intents = [
        ("sessionCacheGet", json!({})),
        ("sessionCacheSet", json!({ "profileJson": "{}" })),
        ("sessionCacheClear", json!({})),
        ("settingGet", json!({ "key": "wifi_only" })),
        ("settingSet", json!({ "key": "wifi_only", "value": "1" })),
        ("settingRemove", json!({ "key": "wifi_only" })),
    ];
    for (kind, fields) in intents {
        assert_eq!(bench.reply(kind, fields), refused, "{kind}");
    }
}

#[test]
fn the_session_photo_slides_thirty_days_and_keeps_the_known_rights() {
    for bench in [Bench::server(), Bench::direct()] {
        bench.open(json!({}));
        assert_eq!(bench.ask("sessionCacheGet", json!({})), json!(null));
        let taken_at = bench.host.now_ms();
        let profile = json!({ "Id": TEST_USER_ID, "Name": "Knaoxtest" }).to_string();
        bench.ask("sessionCacheSet", json!({ "profileJson": profile }));
        assert_eq!(
            bench.ask("sessionCacheGet", json!({})),
            json!({
                "profileJson": profile, "policyJson": null, "cachedAt": taken_at,
                "expiresAt": taken_at + THIRTY_DAYS_MS, "expired": false,
            })
        );
        // Les droits arrivent par un autre chemin ; une photo du profil seul ne les efface pas.
        let policy = json!({ "downloads": true, "lightDownloads": false }).to_string();
        bench.ask(
            "sessionCacheSet",
            json!({ "profileJson": profile, "policyJson": policy }),
        );
        bench.host.advance(86_400_000);
        bench.ask("sessionCacheSet", json!({ "profileJson": profile, "policyJson": null }));
        let pushed = bench.ask("sessionCacheGet", json!({}));
        assert_eq!(pushed["policyJson"], json!(policy));
        // Chaque contact avec le serveur repousse l'échéance.
        assert_eq!(pushed["expiresAt"], taken_at + 86_400_000 + THIRTY_DAYS_MS);

        // Trente jours sans contact : l'entrée est GARDÉE, mais signalée — il faut se reconnecter en ligne.
        bench.host.advance(u64::try_from(THIRTY_DAYS_MS).expect("un délai") + 1);
        let stale = bench.ask("sessionCacheGet", json!({}));
        assert_eq!(
            (&stale["expired"], &stale["policyJson"]),
            (&json!(true), &json!(policy))
        );

        bench.ask("sessionCacheClear", json!({}));
        assert_eq!(bench.ask("sessionCacheGet", json!({})), json!(null));
    }
}

#[test]
fn the_session_photo_is_the_one_of_the_account_of_the_device() {
    let bench = Bench::server();
    bench.open(json!({}));
    bench.ask("sessionCacheSet", json!({ "profileJson": "{\"Name\":\"compte\"}" }));
    // Un profil ouvert : il ne lit pas la photo du compte, et n'en écrit aucune.
    enter_profile(&bench);
    assert_eq!(bench.ask("sessionCacheGet", json!({})), json!(null));
    let refused = json!({ "status": "refused", "code": "offline_profile_session" });
    assert_eq!(bench.reply("sessionCacheSet", json!({ "profileJson": "{}" })), refused);
    assert_eq!(bench.reply("sessionCacheClear", json!({})), refused);
    leave_profile(&bench);
    assert_eq!(
        bench.ask("sessionCacheGet", json!({}))["profileJson"],
        "{\"Name\":\"compte\"}"
    );
    // Un autre compte sur l'appareil a la sienne — pas celle d'avant.
    let platform = &bench.host.platform;
    platform.set_item("tentacle_token", "jeton-de-l-autre");
    platform.set_item("tentacle_user", &json!({ "Id": PROFILE, "Name": "Autre" }).to_string());
    bench.host.ask(json!({ "domain": "session", "type": "restore" }));
    assert_eq!(bench.ask("sessionCacheGet", json!({})), json!(null));
}

#[test]
fn a_setting_is_written_then_read_back_under_the_key_the_devices_already_have() {
    let bench = Bench::direct();
    bench.open(json!({}));
    bench.events();
    let get = |key: &str| bench.ask("settingGet", json!({ "key": key }));
    let set = |key: &str, value: &str| bench.ask("settingSet", json!({ "key": key, "value": value }));
    assert_eq!(get("wifi_only"), json!(null));
    set("wifi_only", "0");
    set("storage_root", "/volumes/films");
    set(
        "resume-token:media/film/original-ms1.mkv.part",
        "jeton-de-reprise-factice",
    );
    assert_eq!(get("wifi_only"), "0");
    assert_eq!(get("storage_root"), "/volumes/films");
    // Réécrire remplace ; une autre clé ne bouge pas.
    set("wifi_only", "1");
    assert_eq!(get("wifi_only"), "1");
    assert_eq!(get("storage_root"), "/volumes/films");
    // Un jeton de reprise consommé s'oublie.
    let token = "resume-token:media/film/original-ms1.mkv.part";
    bench.ask("settingRemove", json!({ "key": token }));
    assert_eq!(get(token), json!(null));
    bench.ask("settingRemove", json!({ "key": "jamais-écrite" }));
    // Un réglage n'est pas une liste : rien à relire.
    assert!(bench.events().is_empty());
    // L'étiquette de l'appareil pour la préparation du serveur vit dans la même table.
    let server = Bench::server();
    server.open(json!({}));
    server.ask("settingSet", json!({ "key": "prepare_tag", "value": "étiquette" }));
    assert_eq!(server.ask("settingGet", json!({ "key": "prepare_tag" })), "étiquette");
}

#[test]
fn a_title_the_server_judged_hidden_to_this_account_is_no_longer_read() {
    let bench = Bench::server();
    bench.open(json!({}));
    kept(&bench, "film", b"film");
    kept(&bench, "suite", b"suite");
    // Le dernier verdict du serveur, rangé dans la base : identifiants sans tirets ni casse.
    let hidden = json!({ TEST_USER_ID: ["FILM"] }).to_string();
    bench.ask("settingSet", json!({ "key": "rights_hidden", "value": hidden }));
    assert_eq!(source(&bench, "film"), json!(null));
    assert_eq!(source(&bench, "suite")["absolutePath"], final_path("suite"));
    // Le fichier reste sur l'appareil, intact : le droit revenu, le verdict suivant le rend.
    assert!(bench.files.exists(&final_path("film")));
    // …mais il quitte l'état d'un titre et la liste, comme le mobile le faisait (`filterHiddenOffline`).
    assert_eq!(bench.state("film"), json!(null));
    bench.ask("settingRemove", json!({ "key": "rights_hidden" }));
    assert_eq!(bench.state("film")["status"], "complete");
    assert_eq!(source(&bench, "film")["absolutePath"], final_path("film"));
}
