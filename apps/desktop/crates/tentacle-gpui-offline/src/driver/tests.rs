//! Le pilote contre un vrai serveur HTTP local (boucle locale, port éphémère) : reprise
//! par plage, plage ignorée, refus du serveur, arrêt demandé avant le départ.

use std::collections::BTreeMap;
use std::sync::Mutex;

use tentacle_core::offline::events::OfflineTransferRequest;
use tentacle_core::offline::intents::engine_types::OfflineDriverOutcome;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::watch;

use super::transfer::{Flags, Reports, run};

const BODY_LEN: usize = 1000;

fn body() -> Vec<u8> {
    (0..BODY_LEN).map(|i| (i % 251) as u8).collect()
}

/// Un serveur d'un seul fichier. `honor_range` : 206 sur une plage ; sinon 200 entier.
/// `refuse` : 503 + `Retry-After`.
async fn serve(honor_range: bool, refuse: bool) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            let mut buffer = vec![0_u8; 4096];
            let read = socket.read(&mut buffer).await.unwrap_or(0);
            let head = String::from_utf8_lossy(&buffer[..read]).to_ascii_lowercase();
            let from = head
                .lines()
                .find_map(|line| line.strip_prefix("range: bytes="))
                .and_then(|range| {
                    range
                        .trim_end_matches('-')
                        .trim()
                        .trim_end_matches('-')
                        .parse::<usize>()
                        .ok()
                });
            let all = body();
            let reply = match (refuse, honor_range, from) {
                (true, _, _) => {
                    b"HTTP/1.1 503 Service Unavailable\r\nRetry-After: 7\r\nContent-Length: 0\r\n\r\n".to_vec()
                }
                (false, true, Some(from)) => {
                    let part = &all[from..];
                    let mut out =
                        format!("HTTP/1.1 206 Partial Content\r\nContent-Length: {}\r\n\r\n", part.len()).into_bytes();
                    out.extend_from_slice(part);
                    out
                }
                _ => {
                    let mut out = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n", all.len()).into_bytes();
                    out.extend_from_slice(&all);
                    out
                }
            };
            let _ = socket.write_all(&reply).await;
        }
    });
    format!("http://{address}/media")
}

#[derive(Default)]
struct Seen(Mutex<(Vec<i64>, Vec<i64>)>);

impl Reports for Seen {
    fn total(&self, total_bytes: i64) {
        self.0.lock().unwrap().0.push(total_bytes);
    }
    fn bytes(&self, bytes: i64) {
        self.0.lock().unwrap().1.push(bytes);
    }
}

fn request(url: String, part: &std::path::Path, resume_from: i64) -> OfflineTransferRequest {
    OfflineTransferRequest {
        url,
        headers: BTreeMap::from([(
            "Authorization".to_owned(),
            "MediaBrowser Token=\"jeton-factice\"".to_owned(),
        )]),
        part_path: part.to_string_lossy().into_owned(),
        resume_from,
        forget_resume_state: false,
    }
}

fn part_file(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("tentacle-transfer-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir.join("film.part")
}

/// Le client des essais, avec le fournisseur de chiffrement que l'app pose au démarrage
/// (`app.rs`) : sans `native-tls` (parti avec `blitz-net`), reqwest l'exige.
/// Un environnement tokio pour un essai (`#[tokio::test]` demanderait `tokio-macros`).
fn block_on<F: std::future::Future<Output = ()>>(future: F) {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(future)
}

fn http_client() -> reqwest::Client {
    // `ring`, comme le moteur (`tentacle-core-native/src/tls_provider.rs`).
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();
    reqwest::Client::new()
}

#[test]
fn a_resumed_transfer_appends_and_a_full_one_writes_everything() {
    block_on(async {
        let http = http_client();
        let url = serve(true, false).await;
        let part = part_file("resume");
        std::fs::create_dir_all(part.parent().unwrap()).unwrap();
        std::fs::write(&part, &body()[..400]).unwrap();
        let (_flags, receiver) = watch::channel(Flags::default());
        let seen = Seen::default();
        let outcome = run(&http, &request(url, &part, 400), receiver, &seen).await;
        assert_eq!(
            outcome,
            OfflineDriverOutcome::Done {
                status: 206,
                retry_after: None
            }
        );
        assert_eq!(std::fs::read(&part).unwrap(), body());
        let (totals, bytes) = seen.0.lock().unwrap().clone();
        assert_eq!(totals, vec![BODY_LEN as i64]);
        assert_eq!(bytes.last(), Some(&(BODY_LEN as i64)));
    })
}

#[test]
fn an_ignored_range_restarts_from_zero_and_a_refusal_writes_nothing() {
    block_on(async {
        let http = http_client();
        let part = part_file("ignored");
        std::fs::create_dir_all(part.parent().unwrap()).unwrap();
        std::fs::write(&part, b"vieux contenu").unwrap();
        let (_flags, receiver) = watch::channel(Flags::default());
        let outcome = run(
            &http,
            &request(serve(false, false).await, &part, 13),
            receiver,
            &Seen::default(),
        )
        .await;
        assert_eq!(
            outcome,
            OfflineDriverOutcome::Done {
                status: 200,
                retry_after: None
            }
        );
        assert_eq!(std::fs::read(&part).unwrap(), body());

        let (_flags, receiver) = watch::channel(Flags::default());
        let outcome = run(
            &http,
            &request(serve(true, true).await, &part, 0),
            receiver,
            &Seen::default(),
        )
        .await;
        assert_eq!(
            outcome,
            OfflineDriverOutcome::Done {
                status: 503,
                retry_after: Some("7".to_owned())
            }
        );
        assert_eq!(std::fs::read(&part).unwrap(), body());
    })
}

#[test]
fn a_pause_asked_before_the_start_stops_at_once() {
    block_on(async {
        let http = http_client();
        let part = part_file("pause");
        let (flags, receiver) = watch::channel(Flags::default());
        flags
            .send(Flags {
                pause: true,
                cancel: false,
            })
            .unwrap();
        let outcome = run(
            &http,
            &request(serve(true, false).await, &part, 120),
            receiver,
            &Seen::default(),
        )
        .await;
        assert_eq!(outcome, OfflineDriverOutcome::Paused { bytes_known: 120 });
        let (flags, receiver) = watch::channel(Flags::default());
        flags
            .send(Flags {
                pause: false,
                cancel: true,
            })
            .unwrap();
        let outcome = run(
            &http,
            &request(serve(true, false).await, &part, 0),
            receiver,
            &Seen::default(),
        )
        .await;
        assert_eq!(outcome, OfflineDriverOutcome::Canceled);
    })
}
