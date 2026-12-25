//! Les demandes du cœur à la plateforme, servies en NATIF : un seul
//! destinataire, une seule réponse par demande — et rien ne se perd au passage
//! du JavaScript au natif, ni au retour.

use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tentacle_core_native::runtime;

/// Une demande servie : par qui, laquelle, et si le cœur a accepté sa réponse.
#[derive(Debug)]
struct Served {
    by: &'static str,
    id: u64,
    accepted: bool,
}

#[derive(Clone, Default)]
struct Journal(Arc<Mutex<Vec<Served>>>);

impl Journal {
    fn take(&self) -> Vec<Served> {
        std::mem::take(&mut self.0.lock().unwrap())
    }
}

/// Un hôte qui répond aux demandes qu'on lui remet (et ignore le reste) ; `name` signe ses valeurs.
fn answering(name: &'static str, journal: &Journal) -> impl Fn(&str) + Send + 'static {
    let journal = journal.clone();
    move |text| {
        let event: Value = serde_json::from_str(text).unwrap();
        if event["domain"] != "host" {
            return;
        }
        let result = match event["request"]["kind"].as_str() {
            Some("storageGet" | "vaultGet") => json!({ "kind": "value", "value": name }),
            Some("storageSet" | "storageRemove" | "vaultSet" | "vaultRemove") => json!({ "kind": "done" }),
            Some("deviceInfo") => json!({ "kind": "deviceInfo", "device": {
                "platform": "mobile", "deviceName": name, "clientName": "Tentacle TV - Mobile", "appVersion": "1.40.1"
            } }),
            _ => json!({ "kind": "failed", "code": "unsupported" }),
        };
        let (id, journal) = (event["id"].as_u64().unwrap(), journal.clone());
        let reply = json!({ "domain": "host", "type": "response", "id": id, "result": result });
        runtime::dispatch(&reply.to_string(), move |ack| {
            let ack: Value = serde_json::from_str(ack).unwrap();
            let accepted = ack["data"]["accepted"].as_bool().unwrap();
            journal.0.lock().unwrap().push(Served { by: name, id, accepted });
        });
    }
}

fn ask(intent: &Value) -> Value {
    let (sender, reply) = channel();
    runtime::dispatch(&intent.to_string(), move |json| {
        let _ = sender.send(json.to_owned());
    });
    serde_json::from_str(&reply.recv_timeout(Duration::from_secs(20)).unwrap()).unwrap()
}

fn platform() -> Value {
    ask(&json!({ "domain": "probe", "type": "platform", "key": "tentacle_probe", "value": "42" }))
}

/// Écoute sans répondre : ce que voit un abonné ordinaire.
fn listening() -> (runtime::ListenerId, Receiver<String>) {
    let (sender, seen) = channel();
    let id = runtime::subscribe(move |json| {
        let _ = sender.send(json.to_owned());
    });
    (id, seen)
}

/// Chaque demande a eu UNE réponse, de `name`, acceptée.
fn only(journal: &[Served], name: &str) {
    assert!(!journal.is_empty(), "personne n'a répondu");
    assert!(
        journal.iter().all(|served| served.by == name && served.accepted),
        "{journal:?}"
    );
    let mut ids: Vec<u64> = journal.iter().map(|served| served.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), journal.len(), "une demande a eu deux réponses : {journal:?}");
}

// Un seul essai : le cœur est une instance par processus.
#[test]
fn the_platform_is_served_once_and_in_one_place() {
    let journal = Journal::default();
    runtime::start("{}").unwrap();

    // 0. Personne : le refus vient tout de suite, pas après les dix secondes du délai.
    let asked = Instant::now();
    let refused = platform();
    assert_eq!(refused, json!({ "status": "refused", "code": "host_unavailable" }));
    assert!(asked.elapsed() < Duration::from_secs(2), "{:?}", asked.elapsed());

    // 1. L'app d'aujourd'hui : son JavaScript écoute tout et répond.
    let javascript = runtime::subscribe(answering("js", &journal));
    assert_eq!(platform()["data"]["value"], "js");
    only(&journal.take(), "js");

    // 2. Le natif prend le service : le JavaScript, toujours abonné et toujours prêt à
    //    répondre, ne voit plus une seule demande.
    let (ear, heard) = listening();
    let native = runtime::serve_host(answering("natif", &journal));
    assert_eq!(platform()["data"]["value"], "natif");
    only(&journal.take(), "natif");
    assert!(heard.try_iter().all(|event| !event.contains(r#""domain":"host""#)));

    // 3. Le JavaScript dort (ou se recharge) : rien ne change pour le cœur.
    runtime::unsubscribe(javascript);
    assert_eq!(platform()["data"]["value"], "natif");
    only(&journal.take(), "natif");

    // 4. Un second service prend la place ; l'adieu tardif du premier ne l'en déloge pas.
    let second = runtime::serve_host(answering("natif 2", &journal));
    runtime::unsubscribe(native);
    assert_eq!(platform()["data"]["value"], "natif 2");
    only(&journal.take(), "natif 2");

    // 5. Une réponse de trop est refusée par le cœur, sans rien changer.
    let late = json!({ "domain": "host", "type": "response", "id": 1, "result": { "kind": "done" } });
    assert_eq!(ask(&late)["data"]["accepted"], false);

    // 6. Le service parti, un JavaScript revenu reprend la main.
    runtime::unsubscribe(second);
    runtime::unsubscribe(ear);
    runtime::subscribe(answering("js", &journal));
    assert_eq!(platform()["data"]["value"], "js");
    only(&journal.take(), "js");
}
