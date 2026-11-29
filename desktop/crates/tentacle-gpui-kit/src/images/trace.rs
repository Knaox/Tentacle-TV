//! La TRACE des images — pour MESURER (D-32), muette tant que `TENTACLE_NET_TRACE` n'est pas posée :
//! une ligne par image, sur la sortie d'erreur — octets (cache ou réseau), attente d'une place de
//! décodage, décodage. Ni hôte ni identifiant (voir `tentacle-core-native`, `trace.rs`).
use std::sync::OnceLock;
use std::time::Instant;

static ON: OnceLock<bool> = OnceLock::new();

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

pub(super) struct Span {
    start: Instant,
    at: f64,
    what: String,
    fetched: Option<(f64, usize)>,
    decoding: Option<f64>,
}

impl Span {
    pub(super) fn start(url: &str) -> Option<Self> {
        if !on() {
            return None;
        }
        let start = Instant::now();
        let path = url.split_once("://").map_or(url, |(_, rest)| rest);
        let path = path.find('/').map_or("/", |at| &path[at..]);
        // `/Items/<id>/Images/Primary?fillWidth=…` → `Images/Primary?fillWidth=…`
        let what = path.find("/Images/").map_or(path, |at| &path[at + 1..]);
        Some(Self {
            start,
            at: wall_ms(),
            what: mask(what),
            fetched: None,
            decoding: None,
        })
    }
}

/// Toute suite longue de chiffres hexadécimaux (identifiant, étiquette d'image) devient `…`.
fn mask(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    let mut word = String::new();
    for c in path.chars() {
        if c.is_ascii_alphanumeric() || c == '-' {
            word.push(c);
            continue;
        }
        push_word(&mut out, &mut word);
        out.push(c);
    }
    push_word(&mut out, &mut word);
    out
}

fn push_word(out: &mut String, word: &mut String) {
    let hexish = word.len() >= 16 && word.chars().all(|c| c.is_ascii_hexdigit() || c == '-');
    out.push_str(if hexish { "…" } else { word });
    word.clear();
}

fn ms(start: Instant) -> f64 {
    start.elapsed().as_secs_f64() * 1000.0
}

pub(super) fn fetched(span: &mut Option<Span>, bytes: usize) {
    if let Some(span) = span {
        span.fetched = Some((ms(span.start), bytes));
    }
}

pub(super) fn decoding(span: &mut Option<Span>) {
    if let Some(span) = span {
        span.decoding = Some(ms(span.start));
    }
}

pub(super) fn done(span: Option<Span>) {
    let Some(span) = span else { return };
    let (net, bytes) = span.fetched.unwrap_or((0.0, 0));
    let queued = span.decoding.unwrap_or(net);
    eprintln!(
        "[img] t={:.0} {} octets={bytes} reseau={net:.1} attente-decodage={:.1} decodage={:.1}",
        span.at,
        span.what,
        queued - net,
        ms(span.start) - queued
    );
}
