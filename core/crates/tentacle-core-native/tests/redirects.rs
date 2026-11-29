//! Le drapeau `follow_redirects` de l'hôte natif, contre un vrai serveur local :
//! suivie, la redirection mène à la page finale ; refusée, la 3xx revient telle
//! quelle, `Location` lisible — l'appelant revalide l'adresse suivante.

use std::rc::Rc;

use tentacle_core::host::{HttpRequest, LocalTask, Spawner};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

struct NoTasks;

impl Spawner for NoTasks {
    fn spawn(&self, _task: LocalTask) {}
}

/// Un serveur d'une ligne : `/depart` redirige vers `/arrivee`, qui répond 200.
async fn serve(listener: TcpListener) {
    loop {
        let Ok((mut stream, _)) = listener.accept().await else {
            return;
        };
        let mut buffer = [0_u8; 2048];
        let read = stream.read(&mut buffer).await.unwrap_or(0);
        let request = String::from_utf8_lossy(&buffer[..read]);
        let reply = if request.starts_with("GET /depart") {
            "HTTP/1.1 302 Found\r\nLocation: /arrivee\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
        } else {
            "HTTP/1.1 200 OK\r\nContent-Length: 7\r\nConnection: close\r\n\r\narrivee"
        };
        let _ = stream.write_all(reply.as_bytes()).await;
    }
}

#[test]
fn une_redirection_se_suit_ou_revient_telle_quelle() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("tokio");
    runtime.block_on(async {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("port local");
        let address = listener.local_addr().expect("adresse locale");
        tokio::spawn(serve(listener));
        let host = tentacle_core_native::host(Rc::new(NoTasks), None);
        let url = format!("http://{address}/depart");

        let followed = host
            .http
            .send(HttpRequest::get(url.clone()))
            .await
            .expect("redirection suivie");
        assert_eq!(followed.status, 200);
        assert_eq!(followed.body, b"arrivee");

        let kept = host
            .http
            .send(HttpRequest::get(url).redirects(false))
            .await
            .expect("redirection gardée");
        assert_eq!(kept.status, 302);
        assert_eq!(kept.header("location"), Some("/arrivee"));
    });
}
