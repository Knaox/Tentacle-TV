//! Un client HTTP minimal (HTTP/1.1, boucle locale seulement) pour VÉRIFIER ce que le moteur rend : relire
//! Jellyfin ou le serveur de banc, charger une image. Sans dépendance de plus, sans TLS (le banc est local).

use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

use serde_json::Value;

pub struct Reply {
    pub status: u16,
    pub content_type: String,
    pub body: Vec<u8>,
}

impl Reply {
    pub fn json(&self) -> Value {
        serde_json::from_slice(&self.body).unwrap_or(Value::Null)
    }
}

/// Une requête vers `url` (http://127.0.0.1:…), `token` : le jeton Jellyfin (en-tête `MediaBrowser`).
pub fn request(method: &str, url: &str, token: Option<&str>, body: Option<&Value>) -> Reply {
    request_with(method, url, token, body, &[])
}

/// La même, avec des en-têtes en plus (`Range`, ceux qu'un transfert du hors ligne impose).
pub fn request_with(
    method: &str,
    url: &str,
    token: Option<&str>,
    body: Option<&Value>,
    extra: &[(String, String)],
) -> Reply {
    let rest = url.strip_prefix("http://").expect("http seulement");
    let (host, path) = rest
        .split_once('/')
        .map_or((rest, "/".to_owned()), |(host, path)| (host, format!("/{path}")));
    assert!(host.starts_with("127.0.0.1:"), "boucle locale seulement");
    let mut stream = TcpStream::connect(host).expect("le banc répond");
    stream.set_read_timeout(Some(Duration::from_secs(60))).expect("délai");
    let payload = body.map(Value::to_string).unwrap_or_default();
    let mut head = format!("{method} {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\nAccept: */*\r\n");
    if let Some(token) = token {
        head.push_str(&format!(
            "Authorization: MediaBrowser Client=\"banc-recette\", Device=\"banc\", DeviceId=\"banc-recette-verif\", Version=\"0.0.0\", Token=\"{token}\"\r\n"
        ));
    }
    for (name, value) in extra {
        head.push_str(&format!("{name}: {value}\r\n"));
    }
    if body.is_some() {
        head.push_str(&format!(
            "Content-Type: application/json\r\nContent-Length: {}\r\n",
            payload.len()
        ));
    }
    head.push_str("\r\n");
    stream.write_all(head.as_bytes()).expect("envoi");
    stream.write_all(payload.as_bytes()).expect("envoi");
    let mut raw = Vec::new();
    let _ = stream.read_to_end(&mut raw);
    parse(&raw)
}

pub fn get(url: &str, token: Option<&str>) -> Reply {
    request("GET", url, token, None)
}

fn parse(raw: &[u8]) -> Reply {
    let split = raw
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .expect("une réponse HTTP");
    let head = String::from_utf8_lossy(&raw[..split]).to_string();
    let mut body = raw[split + 4..].to_vec();
    let mut lines = head.lines();
    let status = lines
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|code| code.parse().ok())
        .unwrap_or(0);
    let mut content_type = String::new();
    let mut chunked = false;
    for line in lines {
        let lower = line.to_ascii_lowercase();
        if let Some(value) = lower.strip_prefix("content-type:") {
            content_type = value.trim().to_owned();
        }
        if lower.starts_with("transfer-encoding:") && lower.contains("chunked") {
            chunked = true;
        }
    }
    if chunked {
        body = dechunk(&body);
    }
    Reply {
        status,
        content_type,
        body,
    }
}

fn dechunk(mut data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    while let Some(end) = data.windows(2).position(|window| window == b"\r\n") {
        let size_text = String::from_utf8_lossy(&data[..end]).to_string();
        let size = usize::from_str_radix(size_text.split(';').next().unwrap_or("0").trim(), 16).unwrap_or(0);
        if size == 0 {
            break;
        }
        let start = end + 2;
        out.extend_from_slice(&data[start..(start + size).min(data.len())]);
        data = &data[(start + size + 2).min(data.len())..];
    }
    out
}
