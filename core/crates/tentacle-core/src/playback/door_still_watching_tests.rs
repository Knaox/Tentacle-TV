//! « Vous regardez encore ? » PAR LA PORTE, réseau et stockage compris : le
//! réglage relu d'un stockage d'avant, changé, poussé au compte et relu — dans
//! les deux modes —, la relecture bornée, et le silence face à un serveur
//! d'avant.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use super::door_outage_tests::Player;
use crate::accounts::direct::{account_pref_write_body, read_account_pref};
use crate::host::testing::{TEST_TOKEN, TestHost, json_response, path_and_query};
use crate::host::{HttpMethod, HttpRequest};

pub(super) const KEY: &str = "tentacle_still_watching";
const ROUTE: &str = "/api/preferences/still-watching";
const DRAWER: &str = "/DisplayPreferences/tentacle";

/// Un cœur connecté, et le compte qui garde le réglage : la route du serveur
/// Tentacle, ou le rangement du compte chez Jellyfin.
pub(super) struct Account {
    pub player: Player,
    pub name: &'static str,
    /// Ce que le compte garde (la réponse de la route ; le rangement de Jellyfin).
    kept: Rc<RefCell<Value>>,
    from: usize,
}

impl Account {
    /// En direct : le rangement du compte chez Jellyfin, qui garde ce qu'on y écrit.
    pub fn direct() -> Self {
        let host = TestHost::with_direct_session();
        let kept = Rc::new(RefCell::new(
            json!({ "Id": "x", "CustomPrefs": {}, "Client": "tentacle" }),
        ));
        let drawer = kept.clone();
        host.http.handle(move |request| {
            if !path_and_query(&request.url).starts_with(&format!("{DRAWER}?")) {
                return None;
            }
            if request.method == HttpMethod::Post {
                *drawer.borrow_mut() = serde_json::from_slice(request.body.as_deref()?).ok()?;
                return Some(Ok(json_response(204, "")));
            }
            Some(Ok(json_response(200, &drawer.borrow().to_string())))
        });
        Self::of(host, "direct", kept)
    }

    /// Par un serveur Tentacle qui déclare ces capacités, et dont la route
    /// garde ce qu'on lui écrit.
    pub fn server(capabilities: &[&str]) -> Self {
        let host = TestHost::with_server_session();
        let config = json!({ "capabilities": capabilities }).to_string();
        host.http.json(HttpMethod::Get, "/api/config", 200, &config);
        host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
        let defaults = json!({ "enabled": true, "afterMs": 5_400_000, "countdownMs": 10_000 });
        let kept = Rc::new(RefCell::new(json!({ "stored": false, "settings": defaults })));
        let route = kept.clone();
        host.http.handle(move |request| {
            if path_and_query(&request.url) != ROUTE {
                return None;
            }
            if request.method == HttpMethod::Put {
                let settings: Value = serde_json::from_slice(request.body.as_deref()?).ok()?;
                *route.borrow_mut() = json!({ "stored": true, "settings": settings });
            }
            Some(Ok(json_response(200, &route.borrow().to_string())))
        });
        Self::of(host, "serveur", kept)
    }

    fn of(host: TestHost, name: &'static str, kept: Rc<RefCell<Value>>) -> Self {
        Self {
            from: host.http.requests().len(),
            player: Player::on(host),
            name,
            kept,
        }
    }

    pub fn both() -> [Self; 2] {
        [Self::direct(), Self::server(&["playback.stillWatching"])]
    }

    /// Ce que le compte a gardé du réglage ; rien : jamais écrit.
    fn stored(&self) -> Option<Value> {
        match self.name {
            "direct" => read_account_pref(&self.kept.borrow(), "still-watching"),
            _ => (self.kept.borrow()["stored"] == true).then(|| self.kept.borrow()["settings"].clone()),
        }
    }

    /// Le compte garde déjà ce réglage (écrit par un autre appareil).
    fn holds(&self, settings: &Value) {
        if self.name == "direct" {
            let drawer = account_pref_write_body(&self.kept.borrow(), "still-watching", Some(settings));
            *self.kept.borrow_mut() = drawer;
        } else {
            *self.kept.borrow_mut() = json!({ "stored": true, "settings": settings });
        }
    }

    /// Les requêtes faites au compte depuis le début du test : « MÉTHODE chemin ».
    pub fn asked(&self) -> Vec<String> {
        let requests = self.player.host.http.requests();
        let about = |request: &&HttpRequest| {
            let path = path_and_query(&request.url);
            path == ROUTE || path.starts_with(&format!("{DRAWER}?"))
        };
        requests
            .iter()
            .skip(self.from)
            .filter(about)
            .map(|request| {
                let path = path_and_query(&request.url).split('?').next().unwrap_or_default();
                // Le jeton du compte part en en-tête, jamais dans l'adresse.
                let header = request.header_value("Authorization").unwrap_or_default();
                assert!(header.contains(TEST_TOKEN), "{} : {path} sans jeton", self.name);
                assert!(
                    !request.url.contains(TEST_TOKEN),
                    "{} : jeton dans l'adresse",
                    self.name
                );
                format!("{} {path}", request.method.as_str())
            })
            .collect()
    }

    fn local_copy(&self) -> Option<String> {
        self.player.host.platform.item(KEY)
    }
}

/// Le réglage tel que la porte le rend (ses durées sont des nombres flottants).
pub(super) fn settings(enabled: bool, after_ms: u32, countdown_ms: u32) -> Value {
    json!({ "enabled": enabled, "afterMs": f64::from(after_ms), "countdownMs": f64::from(countdown_ms) })
}

/// Le réglage tel qu'il part au compte : `JSON.stringify(settings)`, des entiers.
fn sent_settings(enabled: bool, after_ms: u32, countdown_ms: u32) -> Value {
    json!({ "enabled": enabled, "afterMs": after_ms, "countdownMs": countdown_ms })
}

pub(super) fn copy_text(supported: bool, enabled: bool, after_ms: u32, countdown_ms: u32) -> String {
    format!(
        r#"{{"supported":{supported},"settings":{{"enabled":{enabled},"afterMs":{after_ms},"countdownMs":{countdown_ms}}}}}"#
    )
}

#[test]
fn a_setting_from_an_earlier_storage_is_read_changed_pushed_and_read_again() {
    for account in Account::both() {
        let player = &account.player;
        // Le stockage d'avant : la copie locale écrite par le moteur TypeScript.
        player
            .host
            .platform
            .set_item(KEY, &copy_text(true, true, 7_200_000, 30_000));
        let read = player.ask(json!({ "type": "stillWatchingSettings" }));
        let before = json!({ "supported": true, "available": true, "settings": settings(true, 7_200_000, 30_000) });
        assert_eq!(read, before, "{}", account.name);
        assert!(
            account.asked().is_empty(),
            "{} : la copie locale répond seule",
            account.name
        );

        // Changé : la copie locale d'abord (et le cœur le dit), le compte ensuite.
        let written = player.ask(json!({ "type": "setStillWatching", "patch": { "countdownMs": 60_000 } }));
        let after = settings(true, 7_200_000, 60_000);
        assert_eq!(
            written,
            json!({ "supported": true, "available": true, "settings": after, "pushed": true }),
            "{}",
            account.name
        );
        assert_eq!(account.local_copy(), Some(copy_text(true, true, 7_200_000, 60_000)));
        let kept = sent_settings(true, 7_200_000, 60_000);
        // En valeur : le rangement du compte chez Jellyfin écrit ses nombres en flottants (`7200000.0`).
        let stored = account.stored().unwrap_or(Value::Null);
        assert!(crate::parity::same_json(&stored, &kept), "{} : {stored}", account.name);
        let expected: &[&str] = match account.name {
            "direct" => &["GET /DisplayPreferences/tentacle", "POST /DisplayPreferences/tentacle"],
            _ => &["PUT /api/preferences/still-watching"],
        };
        assert_eq!(account.asked(), expected, "{}", account.name);
        assert_eq!(
            player.said(),
            vec![json!({
                "domain": "playback", "type": "stillWatchingSettings",
                "supported": true, "available": true, "settings": after,
            })]
        );

        // L'application redémarre : un cœur neuf relit le même stockage.
        let restarted = Player::new();
        restarted
            .host
            .platform
            .set_item(KEY, &account.local_copy().unwrap_or_default());
        let reread = restarted.ask(json!({ "type": "stillWatchingSettings" }));
        assert_eq!(reread["settings"], after, "{}", account.name);
        // Personne n'est connecté : la fonction n'est pas montrée, la copie reste lue.
        assert_eq!(reread["available"], false);
        assert_eq!(reread["supported"], true);
    }
}

#[test]
fn the_account_wins_at_sync_and_the_reread_is_bounded_to_one_per_half_minute() {
    for account in Account::both() {
        let player = &account.player;
        let read = player.ask(json!({ "type": "stillWatchingSettings" }));
        assert_eq!(read["supported"], false, "{} : rien n'est prouvé encore", account.name);
        assert_eq!(read["settings"], settings(true, 5_400_000, 10_000));

        // Un autre appareil a réglé le compte : la relecture l'apporte, et le stockage le garde.
        account.holds(&settings(false, 3_600_000, 30_000));
        let synced = player.ask(json!({ "type": "syncStillWatching" }));
        assert_eq!(
            synced,
            json!({ "supported": true, "available": true, "settings": settings(false, 3_600_000, 30_000) }),
            "{}",
            account.name
        );
        assert_eq!(account.local_copy(), Some(copy_text(true, false, 3_600_000, 30_000)));
        assert_eq!(account.asked().len(), 1, "{}", account.name);
        assert_eq!(player.said().len(), 1);

        // Prouvée : une relecture par demi-minute suffit.
        account.holds(&settings(true, 10_800_000, 60_000));
        player.host.advance(29_999);
        assert_eq!(player.ask(json!({ "type": "syncStillWatching" })), synced);
        assert_eq!(account.asked().len(), 1, "{} : pas encore relu", account.name);
        player.host.advance(1);
        let later = player.ask(json!({ "type": "syncStillWatching" }));
        assert_eq!(later["settings"], settings(true, 10_800_000, 60_000));
        assert_eq!(account.asked().len(), 2);

        // Un autre appareil vient de le changer : relu tout de suite.
        account.holds(&settings(true, 3_600_000, 10_000));
        let forced = player.ask(json!({ "type": "syncStillWatching", "force": true }));
        assert_eq!(
            forced["settings"],
            settings(true, 3_600_000, 10_000),
            "{}",
            account.name
        );
        assert_eq!(account.asked().len(), 3);
    }
}

#[test]
fn a_write_the_account_did_not_take_stays_local_and_is_pushed_again_at_the_next_sync() {
    // Le serveur ne répond plus : l'écriture reste dans la copie locale.
    let host = TestHost::with_server_session();
    let config = json!({ "capabilities": ["playback.stillWatching"] }).to_string();
    host.http.json(HttpMethod::Get, "/api/config", 200, &config);
    host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    let player = Player::on(host);
    let written = player.ask(json!({ "type": "setStillWatching", "patch": { "enabled": false } }));
    assert_eq!(written["pushed"], false);
    assert_eq!(written["settings"], settings(false, 5_400_000, 10_000));
    assert_eq!(
        player.host.platform.item(KEY),
        Some(copy_text(false, false, 5_400_000, 10_000))
    );

    // Il revient : la relecture POUSSE d'abord ce qui attendait — elle ne relit pas par-dessus.
    let body = json!({ "stored": true, "settings": settings(false, 5_400_000, 10_000) }).to_string();
    player.host.http.json(HttpMethod::Put, ROUTE, 200, &body);
    let stale = json!({ "stored": true, "settings": settings(true, 7_200_000, 30_000) }).to_string();
    player.host.http.json(HttpMethod::Get, ROUTE, 200, &stale);
    let before = player.host.http.requests().len();
    let synced = player.ask(json!({ "type": "syncStillWatching" }));
    assert_eq!(
        synced,
        json!({ "supported": true, "available": true, "settings": settings(false, 5_400_000, 10_000) })
    );
    let requests = player.host.http.requests();
    let sent: Vec<&HttpRequest> = requests.iter().skip(before).collect();
    assert_eq!(sent.len(), 1, "une seule requête : l'écriture en attente");
    assert_eq!(sent[0].method, HttpMethod::Put);
    assert_eq!(path_and_query(&sent[0].url), ROUTE);
    let pushed: Value = serde_json::from_slice(sent[0].body.as_deref().unwrap_or_default()).unwrap_or_default();
    assert_eq!(pushed, sent_settings(false, 5_400_000, 10_000));
    assert_eq!(
        sent[0].header_value("Authorization"),
        Some(format!("Bearer {TEST_TOKEN}").as_str())
    );
}

#[test]
fn the_settings_choices_are_said_in_words_by_the_door() {
    let host = TestHost::with_direct_session();
    let reply = host.ask(json!({ "domain": "playback", "type": "stillWatchingChoices" }));
    assert_eq!(reply["status"], "ok", "{reply}");
    let ms = |list: &Value| -> Vec<f64> {
        list.as_array()
            .unwrap()
            .iter()
            .map(|c| c["ms"].as_f64().unwrap())
            .collect()
    };
    assert_eq!(
        ms(&reply["data"]["after"]),
        [3_600_000.0, 5_400_000.0, 7_200_000.0, 10_800_000.0]
    );
    assert_eq!(ms(&reply["data"]["countdown"]), [10_000.0, 30_000.0, 60_000.0]);
    assert_eq!(
        reply["data"]["after"][1]["label"]["key"],
        "preferences:stillWatchingHourHalf"
    );
    assert_eq!(
        reply["data"]["countdown"][2]["label"]["key"],
        "preferences:stillWatchingMinute"
    );
}
