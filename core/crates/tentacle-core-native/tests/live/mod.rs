//! Le harnais des essais EN DIRECT (`live_*.rs`) : le vrai moteur natif (son fil, son HTTP, ses sockets),
//! contre le Jellyfin JETABLE du banc de la refonte et son serveur Tentacle (`refonte/BANC.md`).
//!
//! Coupés par défaut : un essai ne tourne que si `TENTACLE_LIVE=1` ET les variables du banc sont là
//! (`. ~/.cache/tentacle-test/refonte/banc/env.sh Knaoxtest`). Sans elles, il ne fait RIEN et réussit.
//! Aucune adresse ni aucun jeton n'est écrit ici, ni imprimé : tout vient de l'environnement.
//!
//! Le moteur est UNE instance par processus : un fichier `live_*.rs` = un processus = un moteur. Un essai
//! à deux comptes relance son propre exécutable (`child`), qui démarre un second moteur.
#![allow(dead_code)]

pub mod http;
pub mod platform;

use std::collections::HashMap;
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tentacle_core_native::runtime;

/// Ce que le banc donne, lu dans l'environnement (`env.sh`).
#[derive(Clone, Debug)]
pub struct Banc {
    pub jellyfin: String,
    pub server: String,
    pub user: String,
    pub password: String,
    pub token: String,
    pub user_id: String,
    pub second_user: String,
    pub second_password: String,
    pub second_token: String,
    pub second_user_id: String,
}

/// Le banc, ou `None` (essai coupé) — le dit une fois sur la sortie d'erreur, sans rien de secret.
pub fn banc() -> Option<Banc> {
    if std::env::var("TENTACLE_LIVE").as_deref() != Ok("1") {
        eprintln!("essai en direct coupé (TENTACLE_LIVE=1 et le banc de la refonte pour l'allumer)");
        return None;
    }
    let var = |key: &str| std::env::var(key).unwrap_or_else(|_| panic!("{key} manque : sourcer banc/env.sh"));
    let jellyfin = var("BANC_JF_URL");
    assert!(jellyfin.starts_with("http://127.0.0.1:"), "banc LOCAL seulement");
    Some(Banc {
        jellyfin,
        server: var("BANC_SERVER_URL"),
        user: var("BANC_JF_USER"),
        password: var("BANC_JF_PASSWORD"),
        token: var("BANC_JF_TOKEN"),
        user_id: var("BANC_JF_USER_ID"),
        second_user: var("BANC_JF2_USER"),
        second_password: var("BANC_JF2_PASSWORD"),
        second_token: var("BANC_JF2_TOKEN"),
        second_user_id: var("BANC_JF2_USER_ID"),
    })
}

/// Le moteur de ce processus, démarré sur une base jetable, la plateforme jouée par `platform`.
pub struct Engine {
    events: Receiver<Value>,
    pub database: std::path::PathBuf,
}

impl Engine {
    /// `platform` : « mobile », « tv », « desktop » — ce que l'appareil dit être.
    pub fn start(tag: &str, platform: &str) -> Self {
        let directory = std::env::temp_dir().join(format!("tentacle-live-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(&directory).expect("dossier d'essai");
        let database = directory.join("core.db");
        runtime::start(&json!({ "databasePath": database }).to_string()).expect("le moteur démarre");
        let events = platform::serve(platform.to_owned());
        Self { events, database }
    }

    /// Le prochain évènement qui satisfait `wanted`, ou `None` après `timeout`.
    pub fn wait_event(&self, timeout: Duration, wanted: impl Fn(&Value) -> bool) -> Option<Value> {
        let deadline = Instant::now() + timeout;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            match self.events.recv_timeout(left) {
                Ok(event) if wanted(&event) => return Some(event),
                Ok(_) => {}
                Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => return None,
            }
        }
    }

    /// Vide les évènements reçus jusqu'ici, et les rend.
    pub fn drain(&self) -> Vec<Value> {
        self.events.try_iter().collect()
    }
}

/// Une intention, sa réponse (60 s au plus : un vrai réseau).
pub fn ask(intent: &Value) -> Value {
    let (sender, replies) = channel::<String>();
    runtime::dispatch(&intent.to_string(), move |reply| {
        let _ = sender.send(reply.to_owned());
    });
    let reply = replies
        .recv_timeout(Duration::from_secs(60))
        .unwrap_or_else(|_| panic!("pas de réponse à {}", intent["type"]));
    serde_json::from_str(&reply).expect("la réponse est du JSON")
}

/// Une intention qui DOIT réussir : ses données. Un refus fait échouer l'essai, code à l'appui.
pub fn ok(intent: &Value) -> Value {
    let reply = ask(intent);
    assert_eq!(
        reply["status"], "ok",
        "{}/{} refusée : {}",
        intent["domain"], intent["type"], reply["code"]
    );
    reply["data"].clone()
}

/// Le code d'un refus (ou `"ok"`).
pub fn code(reply: &Value) -> String {
    if reply["status"] == "ok" {
        "ok".to_owned()
    } else {
        reply["code"].as_str().unwrap_or("?").to_owned()
    }
}

/// Ouvre la session DIRECTE de `user` sur le Jellyfin du banc (mot de passe).
pub fn login_direct(banc: &Banc, user: &str, password: &str) -> Value {
    ok(
        &json!({ "domain": "session", "type": "loginDirect", "baseUrl": banc.jellyfin, "username": user, "password": password }),
    )
}

/// Ouvre la session SERVEUR de `user` sur le serveur de banc.
///
/// Le serveur limite `/api/auth/login` à CINQ essais par minute et par adresse, et tout le
/// chantier s'y connecte depuis 127.0.0.1 : un refus `server_error` (le 429 vu par le moteur)
/// se retente après la fenêtre, trois fois au plus — tout autre refus fait échouer l'essai.
pub fn login_server(banc: &Banc, user: &str, password: &str) -> Value {
    let intent = json!({ "domain": "session", "type": "loginServer", "serverUrl": banc.server, "username": user, "password": password });
    for _ in 0..3 {
        let reply = ask(&intent);
        if reply["status"] == "ok" {
            return reply["data"].clone();
        }
        if reply["code"] != "server_error" {
            break;
        }
        report("loginServer : limite de débit du banc (5 par minute, toutes sessions) — nouvel essai dans 25 s");
        std::thread::sleep(Duration::from_secs(25));
    }
    ok(&intent)
}

/// Les variables d'environnement de l'enfant (l'autre compte devient le compte principal).
pub fn swapped_env(banc: &Banc) -> HashMap<&'static str, String> {
    HashMap::from([
        ("BANC_JF_USER", banc.second_user.clone()),
        ("BANC_JF_PASSWORD", banc.second_password.clone()),
        ("BANC_JF_TOKEN", banc.second_token.clone()),
        ("BANC_JF_USER_ID", banc.second_user_id.clone()),
        ("BANC_JF2_USER", banc.user.clone()),
        ("BANC_JF2_TOKEN", banc.token.clone()),
        ("BANC_JF2_PASSWORD", banc.password.clone()),
        ("BANC_JF2_USER_ID", banc.user_id.clone()),
    ])
}

/// Une ligne lisible pour le rapport (jamais une donnée du compte).
pub fn report(line: &str) {
    eprintln!("[recette] {line}");
}
