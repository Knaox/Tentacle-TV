//! Le banc du moteur PAR LA PORTE : un cœur sur l'hôte de test, une base et
//! un disque en mémoire, les évènements du hors ligne relevés, et un « pilote
//! natif » joué à la main — il écrit dans le `.part`, puis rapporte.

use std::cell::RefCell;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use serde_json::{Value, json};

use crate::host::testing::TestHost;
use crate::offline::engine::files::FileStore;
use crate::offline::engine::testing::{MemoryFiles, ROOT};
use crate::offline::runtime::testing::use_memory_files;

pub struct Bench {
    pub host: TestHost,
    pub files: Rc<MemoryFiles>,
    events: Rc<RefCell<Vec<Value>>>,
}

impl Bench {
    pub fn on(host: TestHost) -> Self {
        let files = use_memory_files(&host.context());
        let events = Rc::new(RefCell::new(Vec::new()));
        let sink = events.clone();
        host.core().subscribe(move |json| {
            let event: Value = serde_json::from_str(json).expect("un évènement est du JSON");
            if event["domain"] == "offline" {
                sink.borrow_mut().push(event);
            }
        });
        Self { host, files, events }
    }

    /// Une session par le serveur Tentacle.
    pub fn server() -> Self {
        Self::on(TestHost::with_server_session())
    }

    /// Une session en direct de Jellyfin.
    pub fn direct() -> Self {
        Self::on(TestHost::with_direct_session())
    }

    fn intent(kind: &str, mut fields: Value) -> Value {
        fields["domain"] = json!("offline");
        fields["type"] = json!(kind);
        fields
    }

    /// Une intention du hors ligne ; rend la réponse entière (refus compris).
    pub fn reply(&self, kind: &str, fields: Value) -> Value {
        self.host.ask(Self::intent(kind, fields))
    }

    /// Une intention ACCEPTÉE ; rend ses données.
    pub fn ask(&self, kind: &str, fields: Value) -> Value {
        let reply = self.reply(kind, fields);
        assert_eq!(reply["status"], "ok", "{kind} : {reply}");
        reply["data"].clone()
    }

    /// La même, SANS laisser avancer les tâches de fond : ce que le cœur
    /// répond avant que le réseau ait parlé.
    pub fn ask_before_background(&self, kind: &str, fields: Value) -> Value {
        let core = self.host.core();
        let text = Self::intent(kind, fields).to_string();
        let mut dispatch = std::pin::pin!(core.dispatch(&text));
        let Poll::Ready(reply) = dispatch.as_mut().poll(&mut Context::from_waker(Waker::noop())) else {
            panic!("{kind} attend quelque chose");
        };
        let reply: Value = serde_json::from_str(&reply).expect("une réponse est du JSON");
        assert_eq!(reply["status"], "ok", "{kind} : {reply}");
        reply["data"].clone()
    }

    /// Une intention qui ATTEND quelque chose (le pilote, le temps) : lancée
    /// en tâche de fond, sa réponse se pose ici quand elle arrive.
    pub fn ask_later(&self, kind: &str, fields: Value) -> Rc<RefCell<Option<Value>>> {
        let reply = Rc::new(RefCell::new(None));
        let (core, sink) = (self.host.core(), reply.clone());
        let text = Self::intent(kind, fields).to_string();
        self.host.spawn(async move {
            let answer = core.dispatch(&text).await;
            *sink.borrow_mut() = serde_json::from_str(&answer).ok();
        });
        self.host.settle();
        reply
    }

    /// Ouvre le moteur sur une base et un disque en mémoire.
    pub fn open(&self, limits: Value) -> Value {
        self.ask("engineOpen", open_fields(limits))
    }

    /// Les évènements du hors ligne depuis le dernier relevé.
    pub fn events(&self) -> Vec<Value> {
        std::mem::take(&mut *self.events.borrow_mut())
    }

    /// Garde un titre ; rend l'identifiant de son fichier.
    pub fn keep(&self, item: Value) -> i64 {
        let outcome = self.ask("enqueue", json!({ "items": [item], "freeBytes": FREE }));
        assert_eq!(outcome["accepted"], true, "{outcome}");
        outcome["fileIds"][0].as_i64().expect("un fichier")
    }

    /// L'état d'un titre pour le compte de la session.
    pub fn state(&self, item_id: &str) -> Value {
        self.ask("stateForItem", json!({ "itemId": item_id }))
    }

    /// Le pilote écrit `body` dans le `.part` (à la suite, s'il reprend).
    pub fn write(&self, request: &Value, body: &[u8]) {
        let part = request["partPath"].as_str().expect("un chemin");
        let written = if request["resumeFrom"].as_i64().unwrap_or(0) > 0 {
            self.files.append_bytes(part, body)
        } else {
            self.files.write_bytes(part, body)
        };
        written.expect("le pilote écrit");
    }

    /// Le pilote rapporte sa fin ; rend les évènements qui suivent.
    pub fn outcome(&self, file_id: i64, outcome: Value) -> Vec<Value> {
        self.ask("driverOutcome", json!({ "fileId": file_id, "outcome": outcome }));
        self.events()
    }

    /// Le pilote écrit `body` et la réponse va au bout (200).
    pub fn deliver(&self, file_id: i64, request: &Value, body: &[u8]) -> Vec<Value> {
        self.write(request, body);
        self.outcome(file_id, json!({ "kind": "done", "status": 200 }))
    }
}

/// Assez de place pour tout ce que les essais gardent, marge comprise.
pub const FREE: i64 = 64 * 1024 * 1024 * 1024;

pub fn open_fields(limits: Value) -> Value {
    json!({ "dbPath": ":memory:", "mediaRoot": ROOT, "limits": limits })
}

/// L'Original d'un film, tel que l'interface le décrit.
pub fn original(item_id: &str, expected_size: i64) -> Value {
    json!({
        "itemId": item_id, "mediaSourceId": "ms1", "variant": "original", "containerExt": "mkv",
        "expectedSize": expected_size, "kind": "movie", "title": item_id, "autoDeleteAfterWatch": false,
    })
}

/// L'Allégé `p720` d'un film.
pub fn light(item_id: &str) -> Value {
    json!({
        "itemId": item_id, "mediaSourceId": "ms1", "variant": "light", "preset": "p720", "containerExt": "mp4",
        "estimatedSize": 1_000, "kind": "movie", "title": item_id, "autoDeleteAfterWatch": false,
    })
}

/// Une coupure réseau, après `bytes_known` octets.
pub fn cut(bytes_known: i64) -> Value {
    json!({ "kind": "failed", "cause": "network", "bytesKnown": bytes_known })
}

/// Les évènements de ce `type`.
pub fn of_type<'a>(events: &'a [Value], kind: &str) -> Vec<&'a Value> {
    events.iter().filter(|event| event["type"] == kind).collect()
}

/// Les types des évènements, dans l'ordre.
pub fn types(events: &[Value]) -> Vec<&str> {
    events.iter().filter_map(|event| event["type"].as_str()).collect()
}

/// Le seul transfert remis au pilote par ces évènements : son fichier, sa demande.
pub fn transfer(events: &[Value]) -> (i64, Value) {
    let all = of_type(events, "transfer");
    assert_eq!(all.len(), 1, "un seul transfert attendu : {events:?}");
    (
        all[0]["fileId"].as_i64().expect("un fichier"),
        all[0]["request"].clone(),
    )
}
