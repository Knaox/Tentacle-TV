//! La TRACE du réseau natif — pour MESURER (D-32), jamais pour déboguer en production : muette tant
//! que `TENTACLE_NET_TRACE` n'est pas posée, et alors une ligne par requête sur la sortie d'erreur :
//! méthode, chemin MASQUÉ, statut, version HTTP, en-têtes reçus, corps lu, octets, requêtes en vol.
//!
//! ⚠️ Ni hôte, ni jeton (il ne va jamais dans une adresse), ni identifiant : toute suite longue de
//! chiffres hexadécimaux (identifiants Jellyfin, jetons d'image) devient `…`.

use std::cell::Cell;
use std::sync::OnceLock;
use std::time::Instant;

/// La trace est-elle demandée ? (Relu une fois.)
static ON: OnceLock<bool> = OnceLock::new();

thread_local! {
    /// Les requêtes en vol sur ce fil (celui du cœur).
    static FLYING: Cell<u32> = const { Cell::new(0) };
}

fn on() -> bool {
    *ON.get_or_init(|| std::env::var_os("TENTACLE_NET_TRACE").is_some())
}

/// L'heure de l'horloge murale en ms (modulo 10⁷) : les lignes du moteur et des images se comparent.
pub(crate) fn wall_ms() -> f64 {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    (now.as_millis() % 10_000_000) as f64
}

/// Une requête suivie, de son départ à son corps lu (`None` : trace muette).
pub(crate) struct Span {
    start: Instant,
    line: String,
    headers_ms: Option<f64>,
}

impl Span {
    pub(crate) fn start(method: &str, url: &str) -> Option<Self> {
        if !on() {
            return None;
        }
        let start = Instant::now();
        let flying = FLYING.with(|flying| {
            flying.set(flying.get() + 1);
            flying.get()
        });
        let at = wall_ms();
        let line = format!("[net] t={at:.0} vol={flying} {method} {}", mask(url));
        Some(Self {
            start,
            line,
            headers_ms: None,
        })
    }

    pub(crate) fn headers(&mut self, status: u16, version: &str) {
        self.headers_ms = Some(self.start.elapsed().as_secs_f64() * 1000.0);
        self.line.push_str(&format!(" {status} {version}"));
    }

    pub(crate) fn done(self, bytes: Option<usize>) {
        FLYING.with(|flying| flying.set(flying.get().saturating_sub(1)));
        let total = self.start.elapsed().as_secs_f64() * 1000.0;
        let headers = self.headers_ms.map_or_else(|| "-".to_owned(), |ms| format!("{ms:.1}"));
        let bytes = bytes.map_or_else(|| "échec".to_owned(), |bytes| bytes.to_string());
        eprintln!("{} ttfb={headers} total={total:.1} octets={bytes}", self.line);
    }
}

/// L'adresse sans hôte ni identifiant : `https://h:8096/Users/<id>/Items?ParentId=<id>&Limit=60`
/// → `/Users/…/Items?ParentId=…&Limit=60`.
fn mask(url: &str) -> String {
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    let path = rest.find('/').map_or("/", |at| &rest[at..]);
    let mut out = String::with_capacity(path.len());
    let mut word = String::new();
    let flush = |word: &mut String, out: &mut String| {
        let hexish = word.len() >= 16 && word.chars().all(|c| c.is_ascii_hexdigit() || c == '-');
        out.push_str(if hexish { "…" } else { word });
        word.clear();
    };
    for c in path.chars() {
        if c.is_ascii_alphanumeric() || c == '-' {
            word.push(c);
        } else {
            flush(&mut word, &mut out);
            out.push(c);
        }
    }
    flush(&mut word, &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::mask;

    #[test]
    fn ni_hote_ni_identifiant() {
        let url = "https://serveur.exemple:8096/Users/0123456789abcdef0123456789abcdef/Items?ParentId=fedcba98-7654-3210-fedc-ba9876543210&Limit=60";
        assert_eq!(mask(url), "/Users/…/Items?ParentId=…&Limit=60");
        assert_eq!(mask("http://h"), "/");
    }
}
