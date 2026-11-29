//! Le MODÈLE du banc, les lecteurs de formes et l'adaptateur, FACE AU VRAI
//! JELLYFIN.
//!
//! `core/contract/jellyfin/syncplay_transcript*.json` sont les relevés de deux
//! séances réelles (Jellyfin 10.11.11, deux comptes ordinaires) : chaque appel
//! REST, et tout ce que la socket de chaque session a reçu. Trois preuves :
//! 1. tout ce que le serveur a envoyé se LIT (`syncplay::wire`) ;
//! 2. le modèle transcrit du code de Jellyfin (`syncplay_server`), à qui l'on
//!    rejoue les mêmes appels aux mêmes instants, envoie à chaque session la
//!    même suite de commandes et d'états — mêmes positions, mêmes délais ;
//! 3. l'adaptateur du cœur fait de ces messages les états de salle attendus.
//!
//! C'est ce modèle que le banc de précision emploie : il n'est plus seulement
//! « ma lecture du code ».

use std::path::PathBuf;

use serde_json::Value;

use super::super::syncplay::{CommandKind, GroupUpdate, SendCommand, SyncPlayAdapter, SyncPlayCall};
use super::syncplay_server::SyncPlayServer;

/// Les deux relevés : la suite d'appels de l'adaptateur (« prêts » dits en pause), puis une séance où
/// les « prêts » sont dits en lecture et où un titre est lancé au-delà de sa durée.
const TRANSCRIPTS: [&str; 2] = ["syncplay_transcript.json", "syncplay_transcript_playing.json"];

fn entries(file: &str) -> Vec<Value> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../contract/jellyfin")
        .join(file);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("relevé illisible : {error}"));
    let file: Value = serde_json::from_str(&text).unwrap_or_else(|error| panic!("relevé mal formé : {error}"));
    file["entries"].as_array().cloned().unwrap_or_default()
}

/// Les appels que le modèle connaît (ceux d'une séance en cours).
const PATHS: &[&str] = &[
    "/SyncPlay/Ready",
    "/SyncPlay/Buffering",
    "/SyncPlay/Pause",
    "/SyncPlay/Unpause",
    "/SyncPlay/Seek",
    "/SyncPlay/Ping",
    "/SyncPlay/SetIgnoreWait",
];

fn session(name: &Value) -> usize {
    usize::from(name == "B")
}

/// Ce qu'une session reçoit, réduit à ce qui se compare.
#[derive(Debug)]
struct Seen {
    what: String,
    position_s: Option<f64>,
    /// L'avance de `When` sur l'émission (ms) : le délai d'une reprise planifiée.
    lead_ms: Option<f64>,
}

fn seen(message: &Value) -> Option<Seen> {
    let data = &message["Data"];
    match message["MessageType"].as_str()? {
        "SyncPlayCommand" => {
            let command = SendCommand::parse(data)?;
            Some(Seen {
                what: format!("{:?}", command.kind),
                position_s: command.position_ticks.map(|ticks| ticks / 10_000_000.0),
                lead_ms: Some(command.when_ms - command.emitted_at_ms),
            })
        }
        "SyncPlayGroupUpdate" => match GroupUpdate::parse(data)? {
            GroupUpdate::StateUpdate { state, reason } => Some(Seen {
                what: format!("{state:?} ({reason})"),
                position_s: None,
                lead_ms: None,
            }),
            _ => None,
        },
        _ => None,
    }
}

#[test]
fn everything_the_real_server_sent_is_read() {
    let (mut commands, mut updates, mut kinds) = (0, 0, Vec::new());
    for entry in TRANSCRIPTS.iter().flat_map(|file| entries(file)) {
        let Some(message) = entry.get("message") else { continue };
        let data = &message["Data"];
        match message["MessageType"].as_str() {
            Some("SyncPlayCommand") => {
                let command = SendCommand::parse(data).unwrap_or_else(|| panic!("commande illisible : {message}"));
                kinds.push(format!("{:?}", command.kind));
                commands += 1;
            }
            Some("SyncPlayGroupUpdate") => {
                let update = GroupUpdate::parse(data).unwrap_or_else(|| panic!("mise à jour illisible : {message}"));
                let name = format!("{update:?}");
                kinds.push(name.split([' ', '{', '(']).next().unwrap_or_default().to_owned());
                updates += 1;
            }
            other => panic!("message inattendu : {other:?}"),
        }
    }
    assert!(
        commands >= 60 && updates >= 60,
        "{commands} commandes, {updates} mises à jour"
    );
    let expected = [
        "Stop",
        "Seek",
        "Pause",
        "Unpause",
        "GroupJoined",
        "UserJoined",
        "UserLeft",
        "StateUpdate",
        "PlayQueue",
        "Gone",
    ];
    for expected in expected {
        assert!(
            kinds.iter().any(|kind| kind == expected),
            "aucun « {expected} » dans les relevés"
        );
    }
}

/// Rejoue au modèle les appels d'un relevé, aux mêmes instants, et compare ce que chaque session reçoit.
/// `scheduled_tolerance_ms` : l'écart admis sur le délai d'une reprise planifiée.
fn compare_model_to(file: &str, min_calls: usize, min_messages: usize, scheduled_tolerance_ms: f64) {
    let entries = entries(file);
    let launch = entries
        .iter()
        .position(|entry| entry["path"] == "/SyncPlay/SetNewQueue")
        .unwrap_or_else(|| panic!("{file} : le relevé ne lance aucun titre"));
    let run_time = entries
        .iter()
        .find_map(|entry| entry["runTimeTicks"].as_f64())
        .unwrap_or(f64::MAX);
    let start_ticks = entries[launch]["body"]["StartPositionTicks"].as_f64().unwrap_or(0.0);
    let mut server = SyncPlayServer::new(2, start_ticks, entries[launch]["at"].as_f64().unwrap_or(0.0));
    server.run_time_ticks = run_time;

    let (mut real, mut model): ([Vec<Seen>; 2], [Vec<Seen>; 2]) = Default::default();
    let mut calls = 0;
    for entry in &entries[launch + 1..] {
        if entry["path"] == "/SyncPlay/Leave" {
            break;
        }
        let known = entry["path"]
            .as_str()
            .and_then(|path| PATHS.iter().copied().find(|known| *known == path));
        if let Some(message) = entry.get("message") {
            real[session(&entry["to"])].extend(seen(message));
        } else if let Some(path) = known {
            let call = SyncPlayCall {
                path,
                body: entry["body"].clone(),
            };
            let now = entry["at"].as_f64().unwrap_or(0.0);
            for (to, message) in server.handle(session(&entry["from"]), &call, now) {
                model[to].extend(seen(&message));
            }
            calls += 1;
        }
    }
    assert!(calls >= min_calls, "{file} : {calls} appels rejoués");
    for (name, (real, model)) in ["A", "B"].into_iter().zip(real.iter().zip(&model)) {
        let story = |list: &[Seen]| list.iter().map(|seen| seen.what.clone()).collect::<Vec<_>>();
        assert_eq!(
            story(model),
            story(real),
            "{file}, session {name} : le modèle ne raconte pas la même séance"
        );
        assert!(
            real.len() >= min_messages,
            "{file}, session {name} : {} messages comparés",
            real.len()
        );
        for (index, (model, real)) in model.iter().zip(real).enumerate() {
            let at = format!("{file}, session {name}, message {index} ({})", real.what);
            if let (Some(model_s), Some(real_s)) = (model.position_s, real.position_s) {
                assert!((model_s - real_s).abs() <= 0.06, "{at} : {model_s} s contre {real_s} s");
            }
            if let (Some(model_ms), Some(real_ms)) = (model.lead_ms, real.lead_ms) {
                // Un délai PLANIFIÉ (reprise) se compare à la milliseconde près ; une heure déjà passée, au
                // temps de traitement du serveur près.
                let tolerance = if real_ms >= 100.0 { scheduled_tolerance_ms } else { 60.0 };
                assert!(
                    (model_ms - real_ms).abs() <= tolerance,
                    "{at} : dans {model_ms} ms contre {real_ms} ms"
                );
            }
        }
    }
}

#[test]
fn the_model_answers_like_the_real_server_to_the_calls_of_the_adapter() {
    // Les délais que l'adaptateur provoque sont FIXES (500 ms, deux fois le ping…) : à 3 ms près.
    compare_model_to(TRANSCRIPTS[0], 22, 25, 3.0);
}

#[test]
fn the_model_answers_like_the_real_server_when_players_say_they_are_playing() {
    // Un « prêt » dit EN LECTURE fait calculer le délai d'après la position du groupe et l'heure du
    // client (`When`) : le modèle, rejoué aux instants d'ENVOI du relevé, ne connaît ni le temps de
    // traitement du serveur ni l'avance de son horloge (~24 ms) — 848 ms relevés contre 936 rejoués.
    // L'adaptateur du cœur ne dit jamais « prêt » en lecture : cette branche ne sert pas au banc.
    compare_model_to(TRANSCRIPTS[1], 18, 14, 120.0);
}

/// Ce que l'ADAPTATEUR du cœur fait de ce que le vrai serveur a envoyé à la session A : une reprise
/// garde son heure convenue (dans le futur), une pause sa position, et le départ vide la salle.
#[test]
fn the_adapter_turns_the_real_messages_into_room_states() {
    for file in TRANSCRIPTS {
        let mut adapter = SyncPlayAdapter::new("moi", "Knaoxtest", "appareil-a");
        let (mut resumes, mut pauses) = (0, 0);
        for entry in entries(file) {
            if entry["to"] != "A" {
                continue;
            }
            let (message, now) = (&entry["message"], entry["at"].as_f64().unwrap_or(0.0));
            if message["MessageType"] == "SyncPlayGroupUpdate" {
                if let Some(update) = GroupUpdate::parse(&message["Data"]) {
                    adapter.on_group_update(&update, now);
                }
                continue;
            }
            let Some(command) = SendCommand::parse(&message["Data"]) else {
                continue;
            };
            let Some(change) = adapter.on_command(&command, now) else {
                continue;
            };
            match command.kind {
                CommandKind::Unpause => {
                    assert!(!change.state.paused, "{file} : une reprise laisse la salle en pause");
                    assert_eq!(
                        change.state.state_at_server_time, command.when_ms,
                        "{file} : l'heure convenue"
                    );
                    resumes += 1;
                }
                CommandKind::Pause => {
                    assert!(change.state.paused, "{file} : une pause laisse la salle en lecture");
                    pauses += 1;
                }
                CommandKind::Seek | CommandKind::Stop => {}
            }
        }
        assert!(
            resumes >= 4 && pauses >= 3,
            "{file} : {resumes} reprises, {pauses} pauses lues"
        );
        assert!(adapter.room().is_none(), "{file} : la salle reste après le départ");
    }
}
