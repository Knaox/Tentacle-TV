//! L'app, jouée : les demandes du moteur à la plateforme (évènements `host`) reçoivent leur réponse par
//! une intention — stockage et coffre en mémoire, une identité d'appareil, le tri du texte (sans casse,
//! nombres compris, comme `Intl.Collator` en « base » + numérique) ; les autres évènements vont au test.

use std::collections::HashMap;
use std::sync::mpsc::{Receiver, Sender, channel};

use serde_json::{Value, json};
use tentacle_core_native::runtime;

/// S'abonne aux évènements du moteur, répond à la plateforme, rend les autres.
pub fn serve(platform: String) -> Receiver<Value> {
    let (all, inbox) = channel::<String>();
    runtime::subscribe(move |event| {
        let _ = all.send(event.to_owned());
    });
    let (others, events) = channel::<Value>();
    std::thread::spawn(move || answer_forever(&platform, &inbox, &others));
    events
}

fn answer_forever(platform: &str, inbox: &Receiver<String>, others: &Sender<Value>) {
    let mut storage = HashMap::<String, String>::new();
    let mut vault = HashMap::<String, String>::new();
    for text in inbox {
        let Ok(event) = serde_json::from_str::<Value>(&text) else {
            continue;
        };
        if event["domain"] != "host" || event.get("request").is_none() {
            let _ = others.send(event);
            continue;
        }
        let request = &event["request"];
        let key = request["key"].as_str().unwrap_or_default().to_owned();
        let value = request["value"].as_str().unwrap_or_default().to_owned();
        let result = match request["kind"].as_str() {
            Some("storageSet") => {
                storage.insert(key, value);
                json!({ "kind": "done" })
            }
            Some("storageGet") => json!({ "kind": "value", "value": storage.get(&key) }),
            Some("storageRemove") => {
                storage.remove(&key);
                json!({ "kind": "done" })
            }
            Some("vaultSet") => {
                vault.insert(key, value);
                json!({ "kind": "done" })
            }
            Some("vaultGet") => json!({ "kind": "value", "value": vault.get(&key) }),
            Some("vaultRemove") => {
                vault.remove(&key);
                json!({ "kind": "done" })
            }
            Some("deviceInfo") => json!({ "kind": "deviceInfo", "device": {
                "platform": platform, "deviceName": format!("Banc recette ({platform})"),
                "clientName": "Tentacle TV - banc", "appVersion": "1.50.0"
            } }),
            Some("collate") => json!({ "kind": "ranks", "ranks": ranks(&request["keys"]) }),
            _ => json!({ "kind": "failed", "code": "unsupported" }),
        };
        let reply = json!({ "domain": "host", "type": "response", "id": event["id"], "result": result });
        runtime::dispatch(&reply.to_string(), |_| {});
    }
}

/// Le rang de chaque clé dans l'ordre trié ; deux clés égales ont le même rang.
fn ranks(keys: &Value) -> Vec<usize> {
    let keys: Vec<String> = keys
        .as_array()
        .map(|all| all.iter().map(|key| key.as_str().unwrap_or("").to_owned()).collect())
        .unwrap_or_default();
    let folded: Vec<(Vec<Part>, usize)> = keys
        .iter()
        .enumerate()
        .map(|(index, key)| (parts(key), index))
        .collect();
    let mut sorted: Vec<&Vec<Part>> = folded.iter().map(|(parts, _)| parts).collect();
    sorted.sort();
    sorted.dedup();
    folded
        .iter()
        .map(|(parts, _)| sorted.iter().position(|candidate| *candidate == parts).unwrap_or(0))
        .collect()
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Part {
    Number(u128),
    Text(String),
}

/// « Titre 10 » après « Titre 2 » ; sans casse ni accents de base (é = e).
fn parts(key: &str) -> Vec<Part> {
    let mut out = Vec::new();
    let mut digits = String::new();
    let mut text = String::new();
    for character in key.chars() {
        if character.is_ascii_digit() {
            if !text.is_empty() {
                out.push(Part::Text(std::mem::take(&mut text)));
            }
            digits.push(character);
        } else {
            if !digits.is_empty() {
                out.push(Part::Number(digits.parse().unwrap_or(u128::MAX)));
                digits.clear();
            }
            text.extend(fold(character));
        }
    }
    if !digits.is_empty() {
        out.push(Part::Number(digits.parse().unwrap_or(u128::MAX)));
    }
    if !text.is_empty() {
        out.push(Part::Text(text));
    }
    out
}

fn fold(character: char) -> impl Iterator<Item = char> {
    let base = match character {
        'à' | 'á' | 'â' | 'ä' | 'À' | 'Á' | 'Â' | 'Ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' | 'Ë' => 'e',
        'î' | 'ï' | 'Î' | 'Ï' => 'i',
        'ô' | 'ö' | 'Ô' | 'Ö' => 'o',
        'ù' | 'û' | 'ü' | 'Ù' | 'Û' | 'Ü' => 'u',
        'ç' | 'Ç' => 'c',
        other => other,
    };
    base.to_lowercase()
}
