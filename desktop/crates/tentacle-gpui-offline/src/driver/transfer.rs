//! UN transfert : tirer le média dans le `.part`, avec reprise par plage, et dire
//! comment il s'est arrêté (`OfflineDriverOutcome`). Le contrat est celui du pilote
//! natif du mobile (`apps/mobile/src/offline/core/transferPilot.ts`).
//!
//! ⚠️ `request.headers` porte le JETON : jamais journalisé, jamais écrit sur le disque.

use std::io::Write;
use std::task::Poll;
use std::time::Instant;

use tentacle_core::offline::events::OfflineTransferRequest;
use tentacle_core::offline::intents::engine_types::{OfflineDriverFailure, OfflineDriverOutcome};
use tokio::sync::watch;

use super::plan::{BodyPlan, Throttle, body_plan, disk_full, expected_total};

/// Les bascules qu'un `signal` du moteur pose sur un transfert en vol.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Flags {
    pub pause: bool,
    pub cancel: bool,
}

/// Le pilote a lâché le transfert (bascules perdues) : arrêter comme une annulation.
const CANCELED: Flags = Flags {
    pause: false,
    cancel: true,
};

/// Ce que le transfert rapporte en chemin.
pub trait Reports: Send {
    fn total(&self, total_bytes: i64);
    fn bytes(&self, bytes: i64);
}

fn stopped(flags: Flags, bytes_known: i64) -> Option<OfflineDriverOutcome> {
    if flags.cancel {
        Some(OfflineDriverOutcome::Canceled)
    } else if flags.pause {
        Some(OfflineDriverOutcome::Paused { bytes_known })
    } else {
        None
    }
}

fn failed(cause: OfflineDriverFailure, bytes_known: i64) -> OfflineDriverOutcome {
    OfflineDriverOutcome::Failed { cause, bytes_known }
}

fn open_part(path: &str, append: bool) -> std::io::Result<std::fs::File> {
    if let Some(dir) = std::path::Path::new(path).parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .append(append)
        .truncate(!append)
        .open(path)
}

pub async fn run(
    client: &reqwest::Client,
    request: &OfflineTransferRequest,
    mut flags: watch::Receiver<Flags>,
    reports: &(dyn Reports + Sync),
) -> OfflineDriverOutcome {
    if let Some(outcome) = stopped(*flags.borrow(), request.resume_from.max(0)) {
        return outcome;
    }
    let mut builder = client.get(&request.url);
    for (name, value) in &request.headers {
        builder = builder.header(name, value);
    }
    if request.resume_from > 0 {
        builder = builder.header("Range", format!("bytes={}-", request.resume_from));
    }
    let send = builder.send();
    let mut response = match race(send, flags.wait_for(|f| f.pause || f.cancel)).await {
        Next::Chunk(Ok(response)) => response,
        Next::Chunk(Err(_)) => return failed(OfflineDriverFailure::Network, request.resume_from.max(0)),
        Next::Stop(current) => {
            return stopped(current.map(|f| *f).unwrap_or(CANCELED), request.resume_from.max(0))
                .unwrap_or(OfflineDriverOutcome::Threw);
        }
    };
    let status = response.status().as_u16();
    let retry_after = response
        .headers()
        .get("retry-after")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let plan = body_plan(status, request.resume_from);
    let BodyPlan::Write { append } = plan else {
        return OfflineDriverOutcome::Done {
            status: i64::from(status),
            retry_after,
        };
    };
    if let Some(total) = expected_total(plan, request.resume_from, response.content_length()) {
        reports.total(total);
    }
    let mut written = if append { request.resume_from } else { 0 };
    let mut file = match open_part(&request.part_path, append) {
        Ok(file) => file,
        Err(error) if disk_full(&error) => return failed(OfflineDriverFailure::DiskFull, written),
        Err(_) => return failed(OfflineDriverFailure::Io, written),
    };
    let mut throttle = Throttle::default();
    loop {
        let chunk = match race(response.chunk(), flags.wait_for(|f| f.pause || f.cancel)).await {
            Next::Chunk(chunk) => chunk,
            Next::Stop(current) => {
                let _ = file.flush();
                return stopped(current.map(|f| *f).unwrap_or(CANCELED), written)
                    .unwrap_or(OfflineDriverOutcome::Threw);
            }
        };
        match chunk {
            Ok(Some(bytes)) => {
                if let Err(error) = file.write_all(&bytes) {
                    let cause = if disk_full(&error) {
                        OfflineDriverFailure::DiskFull
                    } else {
                        OfflineDriverFailure::Io
                    };
                    return failed(cause, written);
                }
                written += bytes.len() as i64;
                if throttle.due(Instant::now()) {
                    reports.bytes(written);
                }
            }
            Ok(None) => break,
            Err(_) => {
                let _ = file.flush();
                return failed(OfflineDriverFailure::Network, written);
            }
        }
    }
    if file.sync_all().is_err() {
        return failed(OfflineDriverFailure::Io, written);
    }
    reports.bytes(written);
    OfflineDriverOutcome::Done {
        status: i64::from(status),
        retry_after,
    }
}

/// Ce qui arrive d'abord : un morceau du corps, ou une demande d'arrêt.
enum Next<C, S> {
    Chunk(C),
    Stop(S),
}

/// `tokio::select!` sans la macro (`tokio-macros` n'est pas au verrou) : l'arrêt d'abord, pour
/// qu'une pause soit vue même quand le corps arrive sans attendre.
async fn race<C, S>(chunk: impl Future<Output = C>, stop: impl Future<Output = S>) -> Next<C, S> {
    let mut chunk = std::pin::pin!(chunk);
    let mut stop = std::pin::pin!(stop);
    std::future::poll_fn(|cx| {
        if let Poll::Ready(stop) = stop.as_mut().poll(cx) {
            return Poll::Ready(Next::Stop(stop));
        }
        chunk.as_mut().poll(cx).map(Next::Chunk)
    })
    .await
}
