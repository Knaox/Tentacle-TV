//! UN tirage : le média dans son `.part`, avec reprise par plage, et comment il s'est arrêté.
//!
//! ⚠️ `request.headers` porte le JETON : jamais journalisé, jamais écrit sur le disque.

use std::io::Write;
use std::task::Poll;
use std::time::{Duration, Instant};

use tentacle_core::host::{PullEnd, PullFailure, PullNews, PullRequest, PullStop};
use tentacle_core::offline::engine::files::real_path;
use tokio::sync::watch;

use super::plan::{BodyPlan, Throttle, body_plan, disk_full, expected_total};

/// Le moteur a lâché le tirage (bascules perdues) : s'arrêter comme à une annulation.
const CANCELED: PullStop = PullStop {
    pause: false,
    cancel: true,
};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);
/// Un serveur muet au milieu d'un corps vaut une coupure : sans ce délai, rien ne relancerait jamais.
/// Plus long que ce qu'une extension met à répondre qu'elle prépare (45 s).
const SILENCE_TIMEOUT: Duration = Duration::from_secs(90);

pub fn client() -> Option<reqwest::Client> {
    // Un fournisseur déjà posé (un autre composant du processus) est gardé.
    let _ = crate::tls_provider::ring_provider().install_default();
    let builder = reqwest::Client::builder()
        .connect_timeout(CONNECT_TIMEOUT)
        .read_timeout(SILENCE_TIMEOUT);
    crate::tls_provider::bench_authority(builder).build().ok()
}

fn stopped(asked: PullStop, bytes: i64) -> Option<PullEnd> {
    if asked.cancel {
        Some(PullEnd::Canceled)
    } else if asked.pause {
        Some(PullEnd::Paused { bytes })
    } else {
        None
    }
}

fn failed(failure: PullFailure, bytes: i64) -> PullEnd {
    PullEnd::Failed { failure, bytes }
}

fn open_part(path: &str, append: bool) -> std::io::Result<std::fs::File> {
    let path = real_path(path);
    if let Some(dir) = path.parent() {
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
    request: &PullRequest,
    mut asked: watch::Receiver<PullStop>,
    news: &(dyn Fn(PullNews) + Send + Sync),
) -> PullEnd {
    if let Some(outcome) = stopped(*asked.borrow(), request.resume_from.max(0)) {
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
    let mut response = match race(send, asked.wait_for(|stop| stop.pause || stop.cancel)).await {
        Next::Chunk(Ok(response)) => response,
        Next::Chunk(Err(_)) => return failed(PullFailure::Network, request.resume_from.max(0)),
        Next::Stop(current) => {
            return stopped(
                current.map(|stop| *stop).unwrap_or(CANCELED),
                request.resume_from.max(0),
            )
            .unwrap_or(PullEnd::Canceled);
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
        return PullEnd::Done { status, retry_after };
    };
    if let Some(total) = expected_total(plan, request.resume_from, response.content_length()) {
        news(PullNews::Total(total));
    }
    let mut written = if append { request.resume_from } else { 0 };
    let mut file = match open_part(&request.part_path, append) {
        Ok(file) => file,
        Err(error) if disk_full(&error) => return failed(PullFailure::DiskFull, written),
        Err(_) => return failed(PullFailure::Io, written),
    };
    let mut throttle = Throttle::default();
    loop {
        let chunk = match race(response.chunk(), asked.wait_for(|stop| stop.pause || stop.cancel)).await {
            Next::Chunk(chunk) => chunk,
            Next::Stop(current) => {
                let _ = file.flush();
                return stopped(current.map(|stop| *stop).unwrap_or(CANCELED), written).unwrap_or(PullEnd::Canceled);
            }
        };
        match chunk {
            Ok(Some(bytes)) => {
                if let Err(error) = file.write_all(&bytes) {
                    let cause = if disk_full(&error) {
                        PullFailure::DiskFull
                    } else {
                        PullFailure::Io
                    };
                    return failed(cause, written);
                }
                written += bytes.len() as i64;
                if throttle.due(Instant::now()) {
                    news(PullNews::Bytes(written));
                }
            }
            Ok(None) => break,
            Err(_) => {
                let _ = file.flush();
                return failed(PullFailure::Network, written);
            }
        }
    }
    if file.sync_all().is_err() {
        return failed(PullFailure::Io, written);
    }
    news(PullNews::Bytes(written));
    PullEnd::Done { status, retry_after }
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
