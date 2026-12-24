//! Le CANAL DE BANC : piloter et relire l'app sans passer devant l'utilisateur. Ouvert par la
//! variable d'environnement `TENTACLE_BENCH_PORT` seulement, sur `127.0.0.1`. Une requête JSON par
//! ligne, une réponse JSON par ligne. Contrat : `apps/desktop/bench/CANAL.md`.
mod ops;
mod play;
mod pointer;
mod report;
pub(crate) mod ribbon;
mod shot;
mod skin;

use std::io::{BufRead, BufReader, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::sync::mpsc;

use gpui::App;
use serde_json::{Value, json};

/// Une requête du banc et la voie de sa réponse.
type Request = (Value, mpsc::Sender<Value>);

pub(crate) fn open(port: u16, cx: &mut App) {
    let listener = match TcpListener::bind((Ipv4Addr::LOCALHOST, port)) {
        Ok(listener) => listener,
        Err(error) => {
            eprintln!("[banc] port {port} indisponible : {}", error.kind());
            return;
        }
    };
    eprintln!("[banc] canal ouvert sur 127.0.0.1:{port}");
    let (tx, rx) = tentacle_gpui_kit::smol_channel::<Request>();
    // Les connexions sont servies hors du fil de l'interface ; chaque requête y revient.
    let spawned = std::thread::Builder::new().name("banc".into()).spawn(move || {
        for stream in listener.incoming().flatten() {
            let tx = tx.clone();
            let _ = std::thread::Builder::new()
                .name("banc-client".into())
                .spawn(move || serve(stream, &tx));
        }
    });
    if spawned.is_err() {
        return;
    }
    cx.spawn(async move |cx| {
        while let Ok((request, reply)) = rx.recv().await {
            let answer = ops::run(&request, cx).await;
            let _ = reply.send(answer);
        }
    })
    .detach();
}

fn serve(stream: TcpStream, tx: &tentacle_gpui_kit::SmolSender<Request>) {
    let Ok(mut writer) = stream.try_clone() else { return };
    for line in BufReader::new(stream).lines() {
        let Ok(line) = line else { return };
        if line.trim().is_empty() {
            continue;
        }
        let answer = match serde_json::from_str::<Value>(&line) {
            Ok(request) => {
                let (reply, wait) = mpsc::channel();
                if tx.send_blocking((request, reply)).is_err() {
                    return;
                }
                wait.recv()
                    .unwrap_or_else(|_| json!({ "ok": false, "error": "closed" }))
            }
            Err(_) => json!({ "ok": false, "error": "bad_json" }),
        };
        if writeln!(writer, "{answer}").is_err() {
            return;
        }
    }
}
