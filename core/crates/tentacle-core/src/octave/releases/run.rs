//! LE DÉROULÉ d'un import de sortie (`releaseFlow.ts`) :
//! - un lien : confié, puis suivi jusqu'à l'album ;
//! - des fichiers : le lot annoncé, chaque fichier envoyé par morceaux, chacun à sa place. Une coupure se réessaie seule (le
//!   serveur dit d'où repartir), puis met l'import EN PAUSE : « Reprendre » rejoue le même sans renvoyer ce qui est reçu. Un
//!   fichier refusé n'arrête pas les autres ;
//! - puis la lecture des titres se suit jusqu'aux albums créés.

use serde_json::{Value, json};

use super::model::LocalFile;
use super::requests::{Failure, Routes};
use super::state::{Flow, Releases, set_flow};
use crate::context::CoreContext;
use crate::freshness;

/// Réessais d'un morceau avant la pause. Le premier, presque immédiat : le relais rend parfois un 502 au premier morceau du
/// fichier suivant (une connexion que l'extension venait de fermer), et la relance passe aussitôt.
pub(super) const RETRY_MS: [u64; 4] = [200, 1_000, 3_000, 8_000];
/// Un morceau : au plus ce que le serveur accepte, jamais plus que ça. Coupé, il se renvoie en entier.
const CHUNK: u64 = 2 * 1024 * 1024;
/// Un fichier que l'appareil ne rend plus.
const GONE: &str = "unreadable";
const POLL_FAST_MS: u64 = 1_000;
const POLL_SLOW_MS: u64 = 2_000;
const POLL_FAST: usize = 20;
/// Au-delà, l'import est donné pour perdu.
const POLL_MAX: usize = 600;

fn settled(job: &Value) -> bool {
    job["state"] == "done" || job["state"] == "failed"
}

/// Fini sans album (un lot déjà importé) n'est pas un échec : la page dit « déjà là ».
fn ended(flow: Flow, job: Value) -> Flow {
    if job["state"] == "failed" {
        let refusal = super::model::read_refusal(job.get("refusal"));
        return Flow { job: Some(job), ..flow }.failed(&refusal);
    }
    Flow {
        phase: "done",
        job: Some(job),
        sending: None,
        refusal: None,
        ..flow
    }
}

async fn follow(context: &CoreContext, routes: &Routes, flow: Flow, mut job: Value) -> Flow {
    let mut flow = Flow {
        phase: "reading",
        job: Some(job.clone()),
        sending: None,
        ..flow
    };
    set_flow(context, flow.clone());
    for turn in 0..POLL_MAX {
        if settled(&job) {
            break;
        }
        let wait = if turn < POLL_FAST { POLL_FAST_MS } else { POLL_SLOW_MS };
        context.timers.wait(wait).await;
        let id = job["jobId"].as_str().unwrap_or_default().to_owned();
        match routes.job(&id).await {
            Ok(next) => job = next,
            Err(failure) if failure.transient => continue,
            Err(failure) => return flow.failed(&failure.refusal),
        }
        flow.job = Some(job.clone());
        set_flow(context, flow.clone());
    }
    if settled(&job) {
        ended(flow, job)
    } else {
        flow.failed("failed")
    }
}

pub(super) async fn link(context: &CoreContext, routes: &Routes, url: &str) -> Flow {
    let flow = Flow::starting("bandcamp");
    set_flow(context, flow.clone());
    match routes.start_link(url).await {
        Ok(job) if settled(&job) => ended(flow, job),
        Ok(job) => follow(context, routes, flow, job).await,
        Err(failure) => flow.failed(&failure.refusal),
    }
}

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
fn held(progress: &Value, size: u64) -> u64 {
    if progress["done"] == true {
        return size;
    }
    progress["received"].as_u64().unwrap_or(0).min(size)
}

/// L'envoi d'un lot : où en est chaque fichier.
struct Sending<'a> {
    context: &'a CoreContext,
    routes: &'a Routes,
    flow: Flow,
    received: Vec<u64>,
    chunk: u64,
    /// Les fichiers que l'appareil n'a plus : le serveur, lui, les attend encore.
    gone: Vec<usize>,
}

impl Sending<'_> {
    fn moved(&mut self, at: usize, received: u64) {
        self.received[at] = received;
        self.flow.sent = self.received.iter().sum();
        set_flow(self.context, self.flow.clone());
    }

    /// Un fichier, morceau après morceau. `Err` : refusé, ou une coupure qui dure.
    async fn file(&mut self, at: usize, file: &LocalFile, upload: &str) -> Result<(), Failure> {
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
    fn refuse(&mut self, at: usize, size: u64, refusal: &str) {
        self.mark(at, refusal);
        self.moved(at, size);
    }
}

/// Des fichiers. `resumed` : l'import mis en pause ; on demande au serveur ce qu'il tient de chacun, et on repart de là.
pub(super) async fn files(
    context: &CoreContext,
    routes: &Routes,
    files: &[LocalFile],
    album_hint: Option<&str>,
    resumed: Option<Value>,
) -> Flow {
    let resuming = resumed.is_some();
    let flow = Flow {
        total: files.iter().map(|file| file.size).sum(),
        phase: if resuming { "sending" } else { "starting" },
        job: resumed.clone(),
        ..Flow::starting("files")
    };
    set_flow(context, flow.clone());
    let job = match resumed {
        Some(job) => job,
        None => match routes.start_files(files, album_hint).await {
            Ok(job) => job,
            Err(failure) => return flow.failed(&failure.refusal),
        },
    };
    let entries: Vec<Value> = job["files"].as_array().cloned().unwrap_or_default();
    let waits = |entry: &Value| entry["state"] == "waiting" || entry["state"] == "receiving";
    let size_of = |entry: &Value| entry["size"].as_u64().unwrap_or(0);
    let received = entries.iter().map(|entry| {
        if waits(entry) {
            entry["received"].as_u64().unwrap_or(0)
        } else {
            size_of(entry)
        }
    });
    let mut sending = Sending {
        context,
        routes,
        received: received.collect(),
        chunk: job["chunkBytes"]
            .as_u64()
            .filter(|chunk| *chunk > 0)
            .unwrap_or(CHUNK)
            .min(CHUNK),
        gone: Vec::new(),
        flow: Flow {
            phase: "sending",
            job: Some(job),
            ..flow
        },
    };
    sending.flow.sent = sending.received.iter().sum();
    set_flow(context, sending.flow.clone());
    for (at, (file, entry)) in files.iter().zip(&entries).enumerate() {
        if !waits(entry) {
            continue;
        }
        sending.flow.sending = Some(at);
        set_flow(context, sending.flow.clone());
        let upload = entry["uploadId"].as_str().unwrap_or_default();
        let known = if resuming {
            Some(routes.uploaded(upload).await)
        } else {
            None
        };
        let sent = match known {
            Some(Err(failure)) => Err(failure),
            Some(Ok(progress)) => {
                sending.received[at] = held(&progress, file.size);
                sending.file(at, file, upload).await
            }
            None => sending.file(at, file, upload).await,
        };
        match sent {
            Ok(()) => {}
            Err(failure) if failure.transient => {
                return Flow {
                    phase: "paused",
                    sending: None,
                    refusal: Some(failure.refusal),
                    ..sending.flow
                };
            }
            Err(failure) => sending.refuse(at, size_of(entry), &failure.refusal),
        }
    }
    let (flow, gone) = (sending.flow, !sending.gone.is_empty());
    let job = flow.job.clone().unwrap_or(Value::Null);
    if gone && !settled(&job) {
        // Le serveur attendrait un jour ces octets : l'import se clôt sur ce qui est arrivé.
        routes.cancel(flow.job_id().unwrap_or_default()).await;
        let made = job["albums"].as_array().is_some_and(|albums| !albums.is_empty());
        return if made { ended(flow, job) } else { flow.failed(GONE) };
    }
    if settled(&job) {
        return ended(flow, job);
    }
    let sent = flow.total;
    follow(context, routes, Flow { sent, ..flow }, job).await
}

/// Pose le dernier pas ; un import abouti fait relire ce qui le montre.
pub(super) fn finish(context: &CoreContext, flow: Flow) -> Flow {
    let done = flow.phase == "done";
    set_flow(context, flow.clone());
    if done {
        // Les albums touchés ont pu être complétés : leur page d'avant ne se montre pas.
        crate::octave::rows::forget(context);
        freshness::music::release_ended(context);
    }
    if flow.ended() {
        context.with_state(|state: &mut Releases| {
            state.files = Vec::new();
            state.album_hint = None;
        });
    }
    flow
}
