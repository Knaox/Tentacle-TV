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

/// Le CHRONO d'un rendu (banc seulement) : à sa fin, `draw` (durée en microsecondes) s'écrit avec
/// le nom de qui a rendu — la mesure « une image de défilement coûte combien ». Sans la variable :
/// rien ne se mesure.
pub struct DrawClock {
    who: &'static str,
    view: String,
    started: Option<Instant>,
}

impl DrawClock {
    pub fn start(who: &'static str, view: &str) -> Self {
        let started = sink().map(|_| Instant::now());
        Self {
            who,
            view: if started.is_some() {
                view.to_owned()
            } else {
                String::new()
            },
            started,
        }
    }
}

impl Drop for DrawClock {
    fn drop(&mut self) {
        if let Some(started) = self.started {
            let micros = started.elapsed().as_micros().to_string();
            mark(self.who, &self.view, &micros);
        }
    }
}

/// Le début d'une IMAGE de la pile (banc seulement) : rien sans la variable.
pub fn frame_start() -> Option<Instant> {
    sink().map(|_| Instant::now())
}

/// La fin de cette image : une sonde PEINTE en dernier dans la pile écrit `frame.stack` (µs depuis le début
/// de son rendu — rendu, mise en page, préparation et peinture de tout ce qu'elle porte).
pub fn frame_end(started: Option<Instant>) -> Option<gpui::AnyElement> {
    use gpui::{IntoElement, Styled, canvas};
    let started = started?;
    Some(
        canvas(
            |_, _, _| (),
            move |_, _, _, _| mark("frame.stack", "", &started.elapsed().as_micros().to_string()),
        )
        .absolute()
        .size_0()
        .into_any_element(),
    )
}
