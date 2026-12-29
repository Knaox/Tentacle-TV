//! LE DÉROULÉ d'un import de sortie (`releaseFlow.ts`) :
//! - un lien : confié, puis suivi jusqu'à l'album ;
//! - des fichiers : le lot annoncé, chaque fichier envoyé par morceaux, chacun à sa place. Une coupure se réessaie seule (le
//!   serveur dit d'où repartir), puis met l'import EN PAUSE : « Reprendre » rejoue le même sans renvoyer ce qui est reçu. Un
//!   fichier refusé n'arrête pas les autres ;
//! - puis la lecture des titres se suit jusqu'aux albums créés.

use serde_json::Value;

use super::model::LocalFile;
use super::requests::Routes;
use super::send::{CHUNK, GONE, Sending, held};
use super::state::{Flow, Releases, set_flow};
use crate::context::CoreContext;
use crate::freshness;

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
