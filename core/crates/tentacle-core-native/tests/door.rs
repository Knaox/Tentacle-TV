//! La porte native, de bout en bout, par ses fonctions C : un vrai
//! client HTTP, un faux Jellyfin sur la boucle locale (aucun réseau).

use std::ffi::{CStr, CString, c_char, c_void};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::mpsc::{Sender, channel};
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use tentacle_core_native::ffi::{tentacle_core_dispatch, tentacle_core_start, tentacle_core_subscribe};

/// Le rappel C : recopie le message et le remet au test par un canal.
unsafe extern "C" fn forward(context: *mut c_void, message: *const c_char, length: usize) {
    // SAFETY : `context` est le `Sender` que ce test a donné, vivant jusqu'à sa fin ;
    // `message` est un texte terminé par un zéro, valable pendant l'appel.
    let (sender, text) = unsafe { (&*(context as *const Sender<String>), CStr::from_ptr(message)) };
    let text = text.to_str().expect("UTF-8").to_owned();
    assert_eq!(text.len(), length);
    let _ = sender.send(text);
}

/// Le rappel d'une RÉPONSE : `context` est un `Sender` en boîte, PRIS ici (une réponse, une
/// fois). Il vit donc jusqu'au retour de `send` : laissé sur la pile de `ask`, il mourait dès la
/// réponse lue — parfois pendant que ce fil-ci finissait encore son `send` (le récepteur voit le
/// message avant la fin du réveil), et le canal était libéré sous lui (panique de `mpmc`, une fois
/// sous forte charge, le 13/11).
unsafe extern "C" fn forward_once(context: *mut c_void, message: *const c_char, length: usize) {
    // SAFETY : `context` vient de `Box::into_raw` dans `ask`, et le cœur ne répond qu'une fois.
    let sender = unsafe { Box::from_raw(context.cast::<Sender<String>>()) };
    // SAFETY : `sender` vit jusqu'à la fin de cet appel ; `message` vaut pendant l'appel.
    unsafe { forward(std::ptr::from_ref(&*sender).cast_mut().cast(), message, length) };
}

/// Un faux Jellyfin : répond à chaque connexion par l'identité publique.
fn fake_jellyfin() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("port libre");
    let address = listener.local_addr().expect("adresse");
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut request = [0_u8; 2048];
            let _ = stream.read(&mut request);
            let body = r#"{"Id":"fake-jellyfin","Version":"10.11.0","ServerName":"Banc"}"#;
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
        }
    });
    format!("http://{address}")
}

/// Un faux serveur de sockets : il renvoie chaque texte reçu, précédé de
/// « écho : », et suit la fermeture que le client demande.
fn echo_sockets() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("port libre");
    let address = listener.local_addr().expect("adresse");
    listener.set_nonblocking(true).expect("écoute non bloquante");
    std::thread::spawn(move || {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("un exécuteur pour le faux serveur");
        runtime.block_on(async move {
            let listener = tokio::net::TcpListener::from_std(listener).expect("écoute");
            while let Ok((stream, _)) = listener.accept().await {
                let Ok(mut socket) = tokio_tungstenite::accept_async(stream).await else {
                    continue;
                };
                while let Some(Ok(message)) = socket.next().await {
                    if let Ok(text) = message.to_text()
                        && message.is_text()
                        && socket.send(format!("écho : {text}").into()).await.is_err()
                    {
                        break;
                    }
                }
            }
        });
    });
    format!("ws://{address}")
}

/// Joue l'app : les demandes du cœur à la plateforme (`host`) reçoivent leur
/// réponse par une intention — un stockage en mémoire, pas de coffre, une
/// identité fixe ; les autres évènements sont rendus au test.
fn serve_the_platform(all_events: std::sync::mpsc::Receiver<String>) -> std::sync::mpsc::Receiver<String> {
    let (others, events) = channel::<String>();
    std::thread::spawn(move || {
        let mut storage = std::collections::HashMap::<String, String>::new();
        for event_json in all_events {
            let event: Value = serde_json::from_str(&event_json).expect("un évènement est du JSON");
            if event["domain"] != "host" {
                let _ = others.send(event_json);
                continue;
            }
            let request = &event["request"];
            let key = request["key"].as_str().unwrap_or_default().to_owned();
            let result = match request["kind"].as_str() {
                Some("storageSet") => {
                    storage.insert(key, request["value"].as_str().unwrap_or_default().to_owned());
                    json!({ "kind": "done" })
                }
                Some("storageGet") => json!({ "kind": "value", "value": storage.get(&key) }),
                Some("storageRemove") => {
                    storage.remove(&key);
                    json!({ "kind": "done" })
                }
                Some("deviceInfo") => json!({ "kind": "deviceInfo", "device": {
                    "platform": "tv", "deviceName": "Apple TV", "clientName": "Tentacle TV - TV", "appVersion": "1.11.0"
                } }),
                _ => json!({ "kind": "failed", "code": "unsupported" }),
            };
            ask(&json!({ "domain": "host", "type": "response", "id": event["id"], "result": result }));
        }
    });
    events
}

fn ask(intent: &Value) -> Value {
    let (sender, replies) = channel::<String>();
    let intent = CString::new(intent.to_string()).expect("pas d'octet nul");
    // SAFETY : le rappel prend le `Sender` (`forward_once`) : il vit jusqu'à la fin de son `send`.
    let context = Box::into_raw(Box::new(sender)).cast::<c_void>();
    unsafe { tentacle_core_dispatch(intent.as_ptr(), forward_once, context) };
    let reply = replies
        .recv_timeout(Duration::from_secs(20))
        .expect("une réponse arrive toujours");
    serde_json::from_str(&reply).expect("la réponse est du JSON")
}

// Un seul test : le cœur est une instance par processus.
#[test]
fn the_three_functions_carry_a_rule_a_call_and_an_event() {
    // Avant le démarrage : un refus, pas une attente.
    assert_eq!(
        ask(&json!({ "domain": "probe", "type": "cards", "count": 1 })),
        json!({ "status": "refused", "code": "not_started" })
    );

    let directory = std::env::temp_dir().join(format!("tentacle-core-door-{}", std::process::id()));
    std::fs::create_dir_all(&directory).expect("dossier d'essai");
    let database = directory.join("core.db");
    let config = CString::new(json!({ "databasePath": database }).to_string()).expect("pas d'octet nul");
    // SAFETY : `config` est un texte C valide.
    assert_eq!(unsafe { tentacle_core_start(config.as_ptr()) }, 0);
    // Un second démarrage garde le cœur en place.
    // SAFETY : idem.
    assert_eq!(unsafe { tentacle_core_start(config.as_ptr()) }, 0);

    let (event_sender, all_events) = channel::<String>();
    // Le canal des évènements doit vivre autant que le processus.
    let event_sender: &'static Sender<String> = Box::leak(Box::new(event_sender));
    // SAFETY : `event_sender` ne meurt jamais.
    unsafe { tentacle_core_subscribe(forward, std::ptr::from_ref(event_sender).cast_mut().cast()) };
    let events = serve_the_platform(all_events);

    // 1. Une règle pure.
    let rule = ask(&json!({ "domain": "capabilities", "type": "resolve", "source": { "version": "1.30.0" } }));
    assert_eq!(rule["status"], "ok");
    assert_eq!(rule["data"]["newestMissingSince"], "1.50.0");

    // 2. Un appel HTTP réel (boucle locale), et l'évènement qui le suit.
    let base_url = fake_jellyfin();
    let info = ask(&json!({ "domain": "session", "type": "serverInfo", "baseUrl": base_url }));
    assert_eq!(
        info["data"],
        json!({ "id": "fake-jellyfin", "version": "10.11.0", "serverName": "Banc", "ready": true })
    );
    let event = events.recv_timeout(Duration::from_secs(5)).expect("un évènement");
    // Le domaine ouvre TOUJOURS le message : l'hôte trie ses évènements sur ce début, sans relire
    // le JSON (`packages/core-native`).
    assert!(event.starts_with(r#"{"domain":"session","type":""#), "{event}");
    let event: Value = serde_json::from_str(&event).unwrap();
    assert_eq!(
        event,
        json!({ "domain": "session", "type": "serverIdentified", "baseUrl": base_url, "serverId": "fake-jellyfin", "ready": true })
    );

    // 3. La base locale, dans un fichier.
    let stored = ask(&json!({ "domain": "probe", "type": "storage", "key": "essai", "value": "42" }));
    assert_eq!(stored["data"]["value"], "42");
    assert_eq!(stored["data"]["persistent"], true);
    assert!(database.exists());

    // 4. La minuterie de l'hôte : une attente réelle, une répétition à côté.
    let timer = ask(&json!({ "domain": "probe", "type": "timer", "delayMs": 200 }));
    let waited = timer["data"]["waitedMs"].as_u64().expect("une durée");
    assert!((200..2_000).contains(&waited), "attendu {waited} ms pour 200 demandées");
    assert!(timer["data"]["ticks"].as_u64().expect("des tours") >= 2);

    // 6. Les services de la plateforme, par la porte : le cœur demande par un
    //    évènement, l'app répond par une intention.
    let platform = ask(&json!({ "domain": "probe", "type": "platform", "key": "tentacle_probe", "value": "42" }));
    assert_eq!(platform["data"]["value"], "42");
    assert_eq!(platform["data"]["vault"], "host_unsupported");
    assert_eq!(platform["data"]["device"]["deviceName"], "Apple TV");
    assert_eq!(platform["data"]["uuid"].as_str().map(str::len), Some(36));
    // Cette app d'essai n'a pas de moteur JavaScript : elle ne sait pas trier du texte, et le dit.
    assert_eq!(platform["data"]["sorted"], json!(null));

    // 5. Une socket réelle (boucle locale) : poignée de main, envoi, écho, fermeture.
    let socket = ask(&json!({ "domain": "probe", "type": "socket", "url": echo_sockets(), "text": "coucou" }));
    assert_eq!(
        socket["data"],
        json!({ "echoed": "écho : coucou", "sendsHeaders": true, "closed": true })
    );
    // Un serveur qui répond autre chose qu'une socket : son refus est nommé, pas attendu.
    let not_a_socket =
        ask(&json!({ "domain": "probe", "type": "socket", "url": base_url.replace("http", "ws"), "text": "x" }));
    assert_eq!(not_a_socket, json!({ "status": "refused", "code": "socket_refused" }));
    let nobody = ask(&json!({ "domain": "probe", "type": "socket", "url": "ws://127.0.0.1:1", "text": "x" }));
    assert_eq!(nobody, json!({ "status": "refused", "code": "unreachable" }));

    // Un serveur qui ne répond pas est un refus nommé.
    let refused = ask(&json!({ "domain": "session", "type": "serverInfo", "baseUrl": "http://127.0.0.1:1" }));
    assert_eq!(refused, json!({ "status": "refused", "code": "unreachable" }));

    let _ = std::fs::remove_dir_all(&directory);
}
