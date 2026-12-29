//! CE QUE L'ADMINISTRATION DIT À UN APPAREIL, par la porte, contre le banc : en connexion DIRECTE (un message, une pause, un saut,
//! par l'API de Jellyfin), puis avec le serveur Tentacle — les mêmes, un réglage enregistré sur un autre appareil, un droit
//! changé, et un compte mis hors de ses heures puis rendu. Le compte principal (`BANC_JF_USER`) administre ; l'appareil est au
//! second (`BANC_JF2_*`). Coupé sans `TENTACLE_LIVE=1`.

mod live;

use std::time::Duration;

use live::{Banc, Engine, http};
use serde_json::{Value, json};

const SOON: Duration = Duration::from_secs(12);
/// Le guet du serveur sur ce qui change dans Jellyfin : une lecture par minute.
const WATCHED: Duration = Duration::from_secs(100);

/// La session Jellyfin de l'appareil : la seule du second compte qui se laisse piloter.
fn device_session(banc: &Banc) -> String {
    for _ in 0..40 {
        let sessions = http::get(&format!("{}/Sessions", banc.jellyfin), Some(&banc.token)).json();
        let found = sessions.as_array().into_iter().flatten().find(|session| {
            session["UserId"] == banc.second_user_id.as_str() && session["SupportsRemoteControl"] == true
        });
        if let Some(id) = found.and_then(|session| session["Id"].as_str()) {
            return id.to_owned();
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    panic!("la session de l'appareil n'est pas pilotable");
}

fn post(banc: &Banc, path: &str, body: Option<&Value>) {
    let reply = http::request("POST", &format!("{}{path}", banc.jellyfin), Some(&banc.token), body);
    assert!(reply.status < 300, "POST {path} : {}", reply.status);
}

/// Un message, une pause, un saut, dits par le tableau de bord de Jellyfin : l'appareil les entend.
fn commanded(engine: &Engine, banc: &Banc, how: &str) {
    let session = device_session(banc);
    let of = |kind: &'static str| move |event: &Value| event["domain"] == "session" && event["type"] == kind;
    engine.drain();
    let message = json!({ "Header": "", "Text": "On coupe dans 5 min", "TimeoutMs": 4_000 });
    post(banc, &format!("/Sessions/{session}/Message"), Some(&message));
    let shown = engine.wait_event(SOON, of("adminMessages")).expect("le message arrive");
    assert_eq!(shown["messages"][0]["text"], "On coupe dans 5 min");
    assert_eq!(shown["messages"][0]["durationMs"], 4_000);
    let gone = engine.wait_event(SOON, of("adminMessages")).expect("il s'efface seul");
    assert_eq!(gone["messages"], json!([]));
    post(banc, &format!("/Sessions/{session}/Playing/Pause"), None);
    let paused = engine.wait_event(SOON, of("remote")).expect("la pause arrive");
    assert_eq!(paused["gesture"]["kind"], "pause");
    post(
        banc,
        &format!("/Sessions/{session}/Playing/Seek?seekPositionTicks=600000000"),
        None,
    );
    let sought = engine.wait_event(SOON, of("remote")).expect("le saut arrive");
    assert_eq!(sought["gesture"], json!({ "kind": "seekTo", "seconds": 60.0 }));
    live::report(&format!("{how} : message, pause et saut entendus"));
}

/// Change la politique du second compte, le reste gardé.
fn policy(banc: &Banc, change: &Value) {
    let path = format!("/Users/{}", banc.second_user_id);
    let user = http::get(&format!("{}{path}", banc.jellyfin), Some(&banc.token)).json();
    let mut policy = user["Policy"].clone();
    policy
        .as_object_mut()
        .expect("sa politique")
        .extend(change.as_object().expect("un changement").clone());
    post(banc, &format!("{path}/Policy"), Some(&policy));
}

/// Un autre appareil du second compte enregistre l'ordre de son accueil.
fn save_home_elsewhere(banc: &Banc) {
    let sign_in = json!({ "username": banc.second_user, "password": banc.second_password });
    let elsewhere = [("X-Forwarded-For".to_owned(), "10.77.0.64".to_owned())];
    let login = format!("{}/api/auth/login", banc.server);
    let token = http::request_with("POST", &login, None, Some(&sign_in), &elsewhere).json()["AccessToken"]
        .as_str()
        .expect("un jeton")
        .to_owned();
    let bearer = [("Authorization".to_owned(), format!("Bearer {token}"))];
    let path = format!("{}/api/preferences/still-watching", banc.server);
    let settings = json!({ "enabled": true, "afterMs": 5_400_000, "countdownMs": 30_000 });
    let saved = http::request_with("PUT", &path, None, Some(&settings), &bearer);
    assert!(saved.status < 300, "réglage enregistré : {}", saved.status);
}

fn blocked_page(engine: &Engine, timeout: Duration) -> Option<Value> {
    let event = engine.wait_event(timeout, |event| {
        event["domain"] == "accounts" && event["type"] == "access"
    })?;
    Some(event["page"].clone())
}

#[test]
fn an_administrator_reaches_the_device_in_both_modes() {
    let Some(banc) = live::banc() else { return };
    policy(&banc, &json!({ "AccessSchedules": [], "IsDisabled": false }));
    let engine = Engine::start("announcements", "mobile");
    let live_start = json!({ "domain": "library", "type": "liveStart" });

    // 1. En direct : Jellyfin seul.
    live::login_direct(&banc, &banc.second_user, &banc.second_password);
    assert_eq!(live::ok(&live_start)["provider"], "jellyfin");
    commanded(&engine, &banc, "en direct");
    live::ok(&json!({ "domain": "session", "type": "logout" }));

    // 2. Avec le serveur Tentacle : son canal.
    live::login_server(&banc, &banc.second_user, &banc.second_password);
    assert_eq!(live::ok(&live_start)["provider"], "tentacle");
    commanded(&engine, &banc, "avec le serveur");

    // 3. Un réglage enregistré ailleurs : la copie de l'appareil suit.
    engine.drain();
    save_home_elsewhere(&banc);
    let followed = engine
        .wait_event(SOON, |event| {
            event["domain"] == "playback" && event["type"] == "stillWatchingSettings"
        })
        .expect("le réglage changé ailleurs arrive");
    live::report(&format!(
        "réglage d'un autre appareil : {}",
        followed["settings"]["afterMs"]
    ));

    // 4. Hors de ses heures : la page, ses mots ; puis les heures rendues, elle se lève et le canal se rouvre.
    engine.drain();
    policy(
        &banc,
        &json!({ "AccessSchedules": [{ "UserId": banc.second_user_id, "DayOfWeek": "Everyday", "StartHour": 24, "EndHour": 24 }] }),
    );
    let page = blocked_page(&engine, WATCHED).expect("le compte se dit bloqué");
    assert_eq!(page["state"], "outsideSchedule", "{page}");
    let zone = json!({ "offsetMinutes": 60, "changes": [] });
    let words = live::ok(&json!({ "domain": "accounts", "type": "accessPage", "lang": "fr", "zone": zone }));
    assert_eq!(words["titleKey"], "outsideSchedule.title");
    assert_eq!(words["actions"], json!(["signOut", "changeServer"]));
    live::report(&format!("bloqué : {words}"));
    policy(&banc, &json!({ "AccessSchedules": [] }));
    // La page se relit au plus toutes les cinq minutes ; l'app qui revient devant la relit tout de suite.
    std::thread::sleep(Duration::from_secs(35));
    for active in [false, true] {
        live::ok(&json!({ "domain": "session", "type": "appActive", "active": active }));
    }
    assert_eq!(blocked_page(&engine, WATCHED), Some(Value::Null), "la page se lève");
    commanded(&engine, &banc, "le compte rendu");

    // 5. Désactivé : Jellyfin révoque son jeton. Réactivé, la page propose de se reconnecter.
    engine.drain();
    policy(&banc, &json!({ "IsDisabled": true }));
    let page = blocked_page(&engine, WATCHED).expect("le compte se dit désactivé");
    assert_eq!(page["state"], "disabled", "{page}");
    policy(&banc, &json!({ "IsDisabled": false }));
    live::report("désactivé puis réactivé");
}
