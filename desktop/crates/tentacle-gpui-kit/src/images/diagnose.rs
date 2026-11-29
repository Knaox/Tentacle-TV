//! Ce qu'une image REFUSÉE dit au journal (E-2, essai de Damien du 24/11 : huit « The image format
//! could not be determined », sans dire lesquelles). Jamais d'hôte, de jeton ni d'identifiant :
//!
//! - sa SOURCE, lue dans le seul chemin (`source`) : Jellyfin (et le genre d'image : Primary,
//!   Backdrop, Logo…), le relais du serveur, Octave, une extension, un avatar de la troupe, un
//!   fichier local, un autre hôte — plus l'extension du fichier s'il en a une (`.svg`) ;
//! - ce que ses premiers octets SONT (`sniff` : JPEG, SVG, HTML, JSON, AVIF, corps vide…) et les
//!   huit premiers en hexadécimal (`head`) — une page d'erreur se reconnaît à `3c 21 64 6f…`.

use std::fmt;

/// Un corps que le décodeur ne sait pas lire : le refus est DÉFINITIF pour l'image tant qu'elle sert
/// (`pipeline.rs` ne la réessaie pas : le même serveur rendrait le même corps).
#[derive(Debug)]
pub(super) struct Unsupported(String);

impl fmt::Display for Unsupported {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Unsupported {}

/// Le refus d'un corps reçu (`source` déjà lue) : son type annoncé, ce qu'il est, ses premiers octets.
pub(super) fn unsupported(source: &str, content_type: Option<&str>, bytes: &[u8]) -> anyhow::Error {
    // Le type seul, sans ses paramètres (`; charset=…`, `; boundary=…`), borné.
    let announced = content_type
        .map(|value| value.split(';').next().unwrap_or("").trim())
        .filter(|value| !value.is_empty() && value.len() <= 64 && value.chars().all(|c| c.is_ascii_graphic()))
        .map_or_else(|| "sans Content-Type".to_owned(), |value| format!("« {value} »"));
    anyhow::Error::new(Unsupported(format!(
        "{source} : format non pris en charge — reçu {announced}, {} ({})",
        sniff(bytes),
        head(bytes)
    )))
}

/// Un décodage en échec : définitif si ce n'est pas un format lisible, sinon (octets tronqués) un
/// échec ordinaire, réessayé.
pub(super) fn undecoded(url: &str, bytes: &[u8], err: anyhow::Error) -> anyhow::Error {
    if !decodable(bytes) {
        return unsupported(&source(url), None, bytes);
    }
    anyhow::anyhow!("{} : {err:#} — {} ({})", source(url), sniff(bytes), head(bytes))
}

/// Ce que le décodeur lit : resvg (`svg.rs`), et le crate `image` pour tout format dont le décodeur
/// est COMPILÉ — les traits s'unifient : GPUI en allume presque tous (BMP, GIF, ICO, TIFF…), jamais
/// l'AVIF. Lu sur le crate lui-même plutôt qu'une liste recopiée, qui refuserait ce qui se décode.
pub(super) fn decodable(bytes: &[u8]) -> bool {
    sniff(bytes) == "SVG" || image::guess_format(bytes).is_ok_and(|format| format.reading_enabled())
}

/// Ce que sont les premiers octets d'un corps.
pub(super) fn sniff(bytes: &[u8]) -> &'static str {
    let b = bytes;
    if b.is_empty() {
        return "corps vide";
    }
    if b.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return "JPEG";
    }
    if b.starts_with(b"\x89PNG\r\n\x1a\n") {
        return "PNG";
    }
    if b.len() >= 12 && &b[..4] == b"RIFF" && &b[8..12] == b"WEBP" {
        return "WebP";
    }
    if b.starts_with(b"GIF87a") || b.starts_with(b"GIF89a") {
        return "GIF";
    }
    if b.len() >= 12 && &b[4..8] == b"ftyp" {
        return match &b[8..12] {
            b"avif" | b"avis" => "AVIF",
            b"heic" | b"heix" | b"mif1" | b"msf1" | b"hevc" => "HEIC",
            _ => "conteneur ISO (ftyp)",
        };
    }
    if b.starts_with(b"\0\0\0\x0cJXL ") || b.starts_with(&[0xFF, 0x0A]) {
        return "JPEG XL";
    }
    if b.starts_with(b"BM") {
        return "BMP";
    }
    if b.starts_with(b"II*\0") || b.starts_with(b"MM\0*") {
        return "TIFF";
    }
    if b.starts_with(&[0, 0, 1, 0]) {
        return "ICO";
    }
    text_kind(b)
}

/// Un corps de TEXTE : SVG, HTML (une page d'erreur, la page du client web), XML, JSON, texte.
fn text_kind(bytes: &[u8]) -> &'static str {
    let start = &bytes[..bytes.len().min(512)];
    let start = start.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(start);
    let text = String::from_utf8_lossy(start).trim_start().to_ascii_lowercase();
    if text.starts_with('<') {
        // Une page HTML d'abord : elle peut porter une icône `<svg>` dès ses premières lignes.
        if text.starts_with("<!doctype html") || text.contains("<html") || text.contains("<head") {
            return "HTML";
        }
        if text.contains("<svg") {
            return "SVG";
        }
        return "XML";
    }
    if text.starts_with('{') || text.starts_with('[') {
        return "JSON";
    }
    if start
        .iter()
        .all(|&byte| byte.is_ascii_graphic() || byte.is_ascii_whitespace())
    {
        return "texte";
    }
    "inconnu"
}

/// Les huit premiers octets, en hexadécimal (« 3c 21 64 6f 63 74 79 70 »).
pub(super) fn head(bytes: &[u8]) -> String {
    let shown: Vec<String> = bytes.iter().take(8).map(|byte| format!("{byte:02x}")).collect();
    if shown.is_empty() {
        "—".to_owned()
    } else {
        shown.join(" ")
    }
}

/// D'où vient l'image, lu dans son CHEMIN seul (ni hôte, ni requête, ni identifiant).
pub(super) fn source(url: &str) -> String {
    if url.starts_with("file://") {
        return format!("fichier local{}", extension(url));
    }
    if url.starts_with("data:") {
        return "adresse data:".to_owned();
    }
    let path = url
        .split_once("://")
        .map_or(url, |(_, rest)| rest.find('/').map_or("", |at| &rest[at..]));
    let path = path.split(['?', '#']).next().unwrap_or(path);
    let lower = path.to_ascii_lowercase();
    let genre = if lower.starts_with("/api/jellyfin/") {
        "Jellyfin par le relais du serveur".to_owned()
    } else if lower.starts_with("/api/music/") {
        "Octave (serveur)".to_owned()
    } else if let Some(rest) = lower.strip_prefix("/api/plugins/") {
        // Le nom d'une extension (son identifiant d'adresse) n'identifie personne ; tout autre segment est tu.
        let name = rest.split('/').next().unwrap_or("");
        let named = !name.is_empty() && name.len() <= 24 && name.chars().all(|c| c.is_ascii_lowercase() || c == '-');
        if named {
            format!("extension « {name} »")
        } else {
            "extension".to_owned()
        }
    } else if lower.starts_with("/api/") {
        "serveur Tentacle".to_owned()
    } else if lower.starts_with("/avatars/") {
        "avatar de la troupe".to_owned()
    } else if lower.contains("/images/") || lower.contains("/trickplay/") {
        "Jellyfin".to_owned()
    } else {
        "autre hôte ou chemin".to_owned()
    };
    format!("{genre}{}{}", image_kind(path), extension(path))
}

/// Le genre d'image de Jellyfin (`…/Images/Backdrop/0` → « Backdrop ») : un mot, jamais un identifiant.
fn image_kind(path: &str) -> String {
    let mut segments = path.split('/');
    while let Some(segment) = segments.next() {
        if segment.eq_ignore_ascii_case("images") {
            let kind = segments.next().unwrap_or("");
            if !kind.is_empty() && kind.len() <= 16 && kind.chars().all(|c| c.is_ascii_alphabetic()) {
                return format!(", {kind}");
            }
        }
    }
    String::new()
}

/// L'extension du dernier segment (« .svg »), si elle en est une.
fn extension(path: &str) -> String {
    let last = path.rsplit('/').next().unwrap_or("");
    match last.rsplit_once('.') {
        Some((stem, ext))
            if !stem.is_empty() && (1..=5).contains(&ext.len()) && ext.chars().all(|c| c.is_ascii_alphanumeric()) =>
        {
            format!(", .{}", ext.to_ascii_lowercase())
        }
        _ => String::new(),
    }
}

#[cfg(test)]
#[path = "diagnose_tests.rs"]
mod tests;
