//! Le banc de l'orchestrateur : un moteur sur une base et un disque en
//! mémoire, et un « pilote » joué à la main — le pendant de `testkit.ts`.

use std::rc::Rc;

use crate::offline::direct::provider::DirectCreds;
use crate::offline::engine::attempt::HostOutcome;
use crate::offline::engine::engine::OfflineEngine;
use crate::offline::engine::engine_types::{EngineOutput, Provider};
use crate::offline::engine::files::FileStore;
use crate::offline::engine::provider::{ServerCreds, ServerPrepare};
use crate::offline::engine::queue::get_file;
use crate::offline::engine::rows::{OfflineFile, OfflineVariant};
use crate::offline::engine::testing::{MemoryFiles, database, enqueue, memory_volume};
use crate::offline::engine::transfer::{DriverFailure, DriverRequest, HostCall};

pub const ITEM: &str = "0123456789abcdef0123456789abcdef";

pub fn server() -> Provider {
    Provider::Tentacle {
        creds: ServerCreds {
            server_url: "https://tentacle.test".to_owned(),
            token: "jeton".to_owned(),
        },
        prepare: None,
    }
}

pub fn server_preparing() -> Provider {
    let Provider::Tentacle { creds, .. } = server() else {
        unreachable!()
    };
    Provider::Tentacle {
        creds,
        prepare: Some(ServerPrepare {
            tag: "appareil".to_owned(),
        }),
    }
}

pub fn direct() -> Provider {
    Provider::Jellyfin(DirectCreds {
        base_url: "https://jellyfin.test".to_owned(),
        authorization: "MediaBrowser Token=\"jeton-utilisateur\"".to_owned(),
    })
}

/// Les deux modes : chaque scénario commun se joue dans l'un puis dans l'autre.
pub fn both() -> [(&'static str, Provider); 2] {
    [("serveur", server()), ("direct", direct())]
}

pub struct Bench {
    pub engine: OfflineEngine,
    pub files: Rc<MemoryFiles>,
}

pub fn bench() -> Bench {
    let (files, volume) = memory_volume();
    Bench {
        engine: OfflineEngine::new(database(), volume),
        files,
    }
}

impl Bench {
    /// Met un titre en file (sans relancer la file).
    pub fn add(&self, item: &str, variant: OfflineVariant, now_ms: i64) -> i64 {
        enqueue(self.engine.db(), item, variant, "compte", now_ms)
    }

    pub fn row(&self, file_id: i64) -> OfflineFile {
        get_file(self.engine.db(), file_id)
            .expect("lecture")
            .expect("le fichier existe")
    }

    /// Le pilote écrit `body` dans le `.part` (à la suite, s'il reprend).
    pub fn write(&self, request: &DriverRequest, body: &[u8]) {
        let written = if request.resume_from > 0 {
            self.files.append_bytes(&request.part_path, body)
        } else {
            self.files.write_bytes(&request.part_path, body)
        };
        written.expect("le pilote écrit");
    }

    /// Le pilote écrit `body` et la réponse va au bout (200).
    pub fn deliver(&mut self, file_id: i64, request: &DriverRequest, body: &[u8], now_ms: i64) -> Vec<EngineOutput> {
        self.write(request, body);
        self.outcome(file_id, done(200), now_ms)
    }

    pub fn outcome(&mut self, file_id: i64, outcome: HostOutcome, now_ms: i64) -> Vec<EngineOutput> {
        self.engine
            .on_driver_outcome(file_id, outcome, now_ms)
            .expect("le rapport passe")
    }
}

pub fn done(status: i64) -> HostOutcome {
    HostOutcome::Done {
        status,
        retry_after: None,
    }
}

pub fn cut(bytes_known: i64) -> HostOutcome {
    HostOutcome::Failed {
        cause: DriverFailure::Network,
        bytes_known,
    }
}

/// Les transferts remis au pilote par ces sorties.
pub fn transfers(outputs: &[EngineOutput]) -> Vec<(i64, DriverRequest)> {
    outputs
        .iter()
        .filter_map(|output| match output {
            EngineOutput::Transfer { file_id, request } => Some((*file_id, request.clone())),
            _ => None,
        })
        .collect()
}

/// Le seul transfert remis au pilote par ces sorties.
pub fn transfer(outputs: &[EngineOutput]) -> (i64, DriverRequest) {
    let mut all = transfers(outputs);
    assert_eq!(all.len(), 1, "un seul transfert attendu : {outputs:?}");
    all.remove(0)
}

pub fn calls(outputs: &[EngineOutput]) -> Vec<HostCall> {
    outputs
        .iter()
        .filter_map(|output| match output {
            EngineOutput::Call(call) => Some(call.clone()),
            _ => None,
        })
        .collect()
}

pub fn playlist(outputs: &[EngineOutput]) -> Option<(i64, String)> {
    outputs.iter().find_map(|output| match output {
        EngineOutput::Playlist { file_id, url, .. } => Some((*file_id, url.clone())),
        _ => None,
    })
}

pub fn finalize_requests(outputs: &[EngineOutput]) -> Vec<i64> {
    outputs
        .iter()
        .filter_map(|output| match output {
            EngineOutput::Finalize { file_id, .. } => Some(*file_id),
            _ => None,
        })
        .collect()
}
