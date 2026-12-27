//! Le tireur contre un vrai serveur HTTP local (boucle locale, port éphémère) : reprise par plage, plage
//! ignorée, refus du serveur, arrêts — et le même chemin entier par son fil à lui, comme le moteur l'emploie.

use std::cell::RefCell;
use std::sync::Mutex;

use tentacle_core::host::{MediaPuller, PullEnd, PullNews, PullRequest, PullStop, PullSwitch};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::watch;

use super::ReqwestPuller;
use super::run::{client, run};

const BODY_LEN: usize = 1000;
const PAUSE: PullStop = PullStop {
    pause: true,
    cancel: false,
};
const CANCEL: PullStop = PullStop {
    pause: false,
    cancel: true,
};

fn body() -> Vec<u8> {
    (0..BODY_LEN).map(|i| (i % 251) as u8).collect()
}

/// Ce que le serveur d'essai fait de la demande.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Manner {
    HonorsRange,
    IgnoresRange,
    /// 503 + `Retry-After` : l'extension prépare encore.
    Refuses,
    /// Il annonce tout, envoie la moitié, puis se tait.
    Stalls,
    /// Il annonce tout, envoie la moitié, puis raccroche.
    HangsUp,
}

fn reply(manner: Manner, from: Option<usize>) -> Vec<u8> {
    let all = body();
    let headed = |status: &str, length: usize, sent: &[u8]| {
        let mut out = format!("HTTP/1.1 {status}\r\nContent-Length: {length}\r\n\r\n").into_bytes();
        out.extend_from_slice(sent);
        out
    };
    match (manner, from) {
        (Manner::Refuses, _) => {
            b"HTTP/1.1 503 Service Unavailable\r\nRetry-After: 7\r\nContent-Length: 0\r\n\r\n".to_vec()
        }
        (Manner::HonorsRange, Some(from)) => headed("206 Partial Content", BODY_LEN - from, &all[from..]),
        (Manner::Stalls | Manner::HangsUp, _) => headed("200 OK", BODY_LEN, &all[..BODY_LEN / 2]),
        _ => headed("200 OK", BODY_LEN, &all),
    }
}

async fn serve(manner: Manner) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let mut quiet = Vec::new();
        while let Ok((mut socket, _)) = listener.accept().await {
            let mut buffer = vec![0_u8; 4096];
            let read = socket.read(&mut buffer).await.unwrap_or(0);
            let head = String::from_utf8_lossy(&buffer[..read]).to_ascii_lowercase();
            let from = head
                .lines()
                .find_map(|line| line.strip_prefix("range: bytes="))
                .and_then(|range| range.trim_end_matches('-').parse::<usize>().ok());
            let _ = socket.write_all(&reply(manner, from)).await;
            if manner == Manner::Stalls {
                quiet.push(socket);
            }
        }
    });
    format!("http://{address}/media")
}

fn request(url: String, part: &std::path::Path, resume_from: i64) -> PullRequest {
    PullRequest {
        url,
        headers: vec![(
            "Authorization".to_owned(),
            "MediaBrowser Token=\"jeton-factice\"".to_owned(),
        )],
        part_path: part.to_string_lossy().into_owned(),
        resume_from,
    }
}

fn part_file(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("tentacle-pull-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("film.part")
}

/// Un environnement tokio pour un essai (`#[tokio::test]` demanderait `tokio-macros`).
fn block_on<F: Future<Output = ()>>(future: F) {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(future);
}

/// Un tirage sans personne pour l'arrêter ; rend aussi ce qu'il a dit en route.
async fn pull(request: &PullRequest, asked: PullStop) -> (PullEnd, Vec<PullNews>) {
    let (_stop, asked) = watch::channel(asked);
    let news = Mutex::new(Vec::new());
    let end = run(&client().unwrap(), request, asked, &|said| {
        news.lock().unwrap().push(said)
    })
    .await;
    (end, news.into_inner().unwrap())
}

fn done(status: u16) -> PullEnd {
    PullEnd::Done {
        status,
        retry_after: None,
    }
}

#[test]
fn a_resumed_transfer_appends_and_says_the_whole_size() {
    block_on(async {
        let part = part_file("resume");
        std::fs::write(&part, &body()[..400]).unwrap();
        let (end, news) = pull(
            &request(serve(Manner::HonorsRange).await, &part, 400),
            PullStop::default(),
        )
        .await;
        assert_eq!(end, done(206));
        assert_eq!(std::fs::read(&part).unwrap(), body());
        assert_eq!(news.first(), Some(&PullNews::Total(BODY_LEN as i64)));
        assert_eq!(news.last(), Some(&PullNews::Bytes(BODY_LEN as i64)));
    });
}

#[test]
fn an_ignored_range_restarts_from_zero_and_a_refusal_writes_nothing() {
    block_on(async {
        let part = part_file("ignored");
        std::fs::write(&part, b"vieux contenu").unwrap();
        let (end, _) = pull(
            &request(serve(Manner::IgnoresRange).await, &part, 13),
            PullStop::default(),
        )
        .await;
        assert_eq!(end, done(200));
        assert_eq!(std::fs::read(&part).unwrap(), body());

        let (end, news) = pull(&request(serve(Manner::Refuses).await, &part, 0), PullStop::default()).await;
        assert_eq!(
            end,
            PullEnd::Done {
                status: 503,
                retry_after: Some("7".to_owned())
            }
        );
        assert!(news.is_empty());
        assert_eq!(std::fs::read(&part).unwrap(), body());
    });
}

#[test]
fn a_stop_asked_before_the_start_touches_nothing() {
    block_on(async {
        let part = part_file("early");
        let address = serve(Manner::HonorsRange).await;
        assert_eq!(
            pull(&request(address.clone(), &part, 120), PAUSE).await.0,
            PullEnd::Paused { bytes: 120 }
        );
        assert_eq!(pull(&request(address, &part, 0), CANCEL).await.0, PullEnd::Canceled);
        assert!(!part.exists());
    });
}

/// Le serveur raccroche au milieu : ce qui est écrit reste, et se dit — la reprise en part.
#[test]
fn a_cut_keeps_what_was_written() {
    block_on(async {
        let part = part_file("cut");
        let (end, _) = pull(&request(serve(Manner::HangsUp).await, &part, 0), PullStop::default()).await;
        assert_eq!(
            end,
            PullEnd::Failed {
                failure: tentacle_core::host::PullFailure::Network,
                bytes: BODY_LEN as i64 / 2
            }
        );
        assert_eq!(std::fs::read(&part).unwrap(), body()[..BODY_LEN / 2]);
    });
}

/// Par le fil du tireur, comme le moteur : une pause posée en route s'entend, le serveur muet compris.
#[test]
fn a_pause_is_heard_on_the_way_even_from_a_silent_server() {
    block_on(async {
        let part = part_file("pause");
        let switch = PullSwitch::default();
        let puller = ReqwestPuller::default();
        let seen = RefCell::new(Vec::new());
        let end = {
            let pauses = switch.clone();
            let news = move |said| {
                if matches!(said, PullNews::Bytes(_)) {
                    pauses.set(PAUSE);
                }
                seen.borrow_mut().push(said);
            };
            puller
                .pull(request(serve(Manner::Stalls).await, &part, 0), switch, &news)
                .await
        };
        assert_eq!(
            end,
            PullEnd::Paused {
                bytes: BODY_LEN as i64 / 2
            }
        );
        assert_eq!(std::fs::read(&part).unwrap().len(), BODY_LEN / 2);
    });
}
