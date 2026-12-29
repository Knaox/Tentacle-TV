//! L'ENVOI d'un fichier : par morceaux, chacun à sa place, repris là où le serveur en est.

use serde_json::{Value, json};

use super::model::LocalFile;
use super::requests::{Failure, Routes};
use super::state::{Flow, set_flow};
use crate::context::CoreContext;

/// Réessais d'un morceau avant la pause. Le premier, presque immédiat : le relais rend parfois un 502 au premier morceau du
/// fichier suivant (une connexion que l'extension venait de fermer), et la relance passe aussitôt.
pub(super) const RETRY_MS: [u64; 4] = [200, 1_000, 3_000, 8_000];
/// Un morceau : au plus ce que le serveur accepte, jamais plus que ça. Coupé, il se renvoie en entier.
pub(super) const CHUNK: u64 = 2 * 1024 * 1024;
/// Un fichier que l'appareil ne rend plus.
pub(super) const GONE: &str = "unreadable";

/// Une tranche du fichier, lue sur l'appareil par son adresse.
#[cfg(not(target_arch = "wasm32"))]
fn slice(file: &LocalFile, offset: u64, length: u64) -> Option<Vec<u8>> {
    use crate::offline::engine::files::{FileStore, StdFiles};
    let length = usize::try_from(length).ok()?;
    let bytes = StdFiles.read_at(&file.uri, offset, length).ok()?;
    (bytes.len() == length).then_some(bytes)
}

/// Une page web n'a pas d'adresse de fichier : elle garde son envoi à elle.
#[cfg(target_arch = "wasm32")]
fn slice(_file: &LocalFile, _offset: u64, _length: u64) -> Option<Vec<u8>> {
    None
}

/// Ce que le serveur tient d'un fichier : tout, ou jusqu'où.
pub(super) fn held(progress: &Value, size: u64) -> u64 {
    if progress["done"] == true {
        return size;
    }
    progress["received"].as_u64().unwrap_or(0).min(size)
}

/// L'envoi d'un lot : où en est chaque fichier.
pub(super) struct Sending<'a> {
    pub context: &'a CoreContext,
    pub routes: &'a Routes,
    pub flow: Flow,
    pub received: Vec<u64>,
    pub chunk: u64,
    /// Les fichiers que l'appareil n'a plus : le serveur, lui, les attend encore.
    pub gone: Vec<usize>,
}

impl Sending<'_> {
    fn moved(&mut self, at: usize, received: u64) {
        self.received[at] = received;
        self.flow.sent = self.received.iter().sum();
        set_flow(self.context, self.flow.clone());
    }

    /// Un fichier, morceau après morceau. `Err` : refusé, ou une coupure qui dure.
    pub async fn file(&mut self, at: usize, file: &LocalFile, upload: &str) -> Result<(), Failure> {
        let mut attempt = 0;
        while self.received[at] < file.size {
            let from = self.received[at];
            let bytes = slice(file, from, self.chunk.min(file.size - from));
            // Un fichier qui a disparu, ou raccourci : il ne partira jamais.
            let Some(bytes) = bytes else {
                self.gone.push(at);
                return Err(Failure::of(GONE, false));
            };
            let failure = match self.routes.put_chunk(upload, from, bytes).await {
                Ok(progress) => {
                    if progress["done"] == true && progress["job"].is_object() {
                        self.flow.job = Some(progress["job"].clone());
                        self.mark_gone();
                    }
                    attempt = 0;
                    self.moved(at, held(&progress, file.size).max(from));
                    continue;
                }
                Err(failure) => failure,
            };
            // Mauvaise place : le serveur dit ce qu'il tient, on repart de là aussitôt. Il ne tient rien de plus : un essai.
            if let Some(received) = failure.received.filter(|received| *received != from) {
                self.moved(at, received.min(file.size));
                continue;
            }
            if !failure.transient || attempt >= RETRY_MS.len() {
                return Err(failure);
            }
            self.context.timers.wait(RETRY_MS[attempt]).await;
            attempt += 1;
            // Le morceau a pu arriver sans que sa réponse revienne.
            if let Ok(progress) = self.routes.uploaded(upload).await {
                self.moved(at, held(&progress, file.size));
            }
        }
        Ok(())
    }

    fn mark(&mut self, at: usize, refusal: &str) {
        if let Some(file) = self.flow.job.as_mut().and_then(|job| job["files"].get_mut(at)) {
            file["state"] = json!("refused");
            file["refusal"] = json!(refusal);
        }
    }

    /// Ce que le serveur ne sait pas : il les dit encore attendus.
    fn mark_gone(&mut self) {
        for at in self.gone.clone() {
            self.mark(at, GONE);
        }
    }

    /// Ce fichier est refusé (trop gros, expiré, illisible) : les autres continuent.
    pub fn refuse(&mut self, at: usize, size: u64, refusal: &str) {
        self.mark(at, refusal);
        self.moved(at, size);
    }
}
