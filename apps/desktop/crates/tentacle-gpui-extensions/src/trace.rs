//! La TRACE de réactivité (banc seulement) : avec `TENTACLE_EXT_TRACE=<fichier>`, chaque moment
//! d'un volet s'y écrit en une ligne JSON (`ms` depuis le lancement) — le clic qui change d'état,
//! la vue servie du cache, la réponse du moteur, un geste parti et revenu. C'est la mesure « clic →
//! image » du palier « ultra réactif ». Sans la variable : rien ne s'écrit, rien ne coûte.
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

struct Sink {
    file: Mutex<File>,
    start: Instant,
}

fn sink() -> Option<&'static Sink> {
    static SINK: OnceLock<Option<Sink>> = OnceLock::new();
    SINK.get_or_init(|| {
        let path = std::env::var_os("TENTACLE_EXT_TRACE")?;
        let file = OpenOptions::new().create(true).append(true).open(path).ok()?;
        Some(Sink {
            file: Mutex::new(file),
            start: Instant::now(),
        })
    })
    .as_ref()
}

/// Écrit un moment : `event` (un mot), `view` (la route de la vue), `detail` (un mot de plus).
pub fn mark(event: &str, view: &str, detail: &str) {
    let Some(sink) = sink() else { return };
    let line = serde_json::json!({
        "ms": sink.start.elapsed().as_secs_f64() * 1000.0,
        "event": event,
        "view": view,
        "detail": detail,
    });
    if let Ok(mut file) = sink.file.lock() {
        let _ = writeln!(file, "{line}");
    }
}
