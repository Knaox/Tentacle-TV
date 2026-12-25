//! Le JOURNAL de l'app : la sortie d'erreur ET un fichier du dossier de données
//! (`logs/tentacle-gpui.log`), au niveau de `RUST_LOG` (`error`, `warn`, `info`, `debug`, `trace` ;
//! `warn` par défaut). « Regarder ensemble » s'y écrit toujours : deux appareils qui ne se suivent pas ne
//! se rejouent pas à la demande. Le chemin du fichier est dit au lancement.
//!
//! ⚠️ Rien de ce qui s'écrit ici ne porte une adresse de serveur, un jeton ou un pseudo : un refus
//! se journalise par son CODE.
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

use log::{Level, LevelFilter, Log, Metadata, Record};

/// La rubrique écrite quel que soit le niveau (`tentacle_core::watch_together::journal`).
const ALWAYS: &str = "watch-together";

struct Journal {
    level: LevelFilter,
    started: Instant,
    file: Mutex<Option<File>>,
}

impl Log for Journal {
    fn enabled(&self, metadata: &Metadata) -> bool {
        metadata.level() <= self.level || (metadata.target() == ALWAYS && self.level != LevelFilter::Off)
    }

    fn log(&self, record: &Record) {
        if !self.enabled(record.metadata()) {
            return;
        }
        let mark = match record.level() {
            Level::Error => "ERREUR",
            Level::Warn => "AVIS",
            Level::Info => "INFO",
            Level::Debug => "DÉTAIL",
            Level::Trace => "TRACE",
        };
        let line = format!(
            "{:>9.3} {mark:<6} {} — {}\n",
            self.started.elapsed().as_secs_f64(),
            origin(record.target(), record.file(), record.line()),
            record.args()
        );
        eprint!("{line}");
        if let Ok(mut file) = self.file.lock()
            && let Some(file) = file.as_mut()
        {
            let _ = file.write_all(line.as_bytes());
        }
    }

    fn flush(&self) {}
}

/// D'où vient cette ligne. GPUI ne nomme pas ses erreurs (« window not found », sans rubrique) : on dit alors le fichier
/// et la ligne qui les ont écrites, sans le chemin de la machine qui a compilé.
fn origin(target: &str, file: Option<&str>, line: Option<u32>) -> String {
    if !target.is_empty() {
        return target.to_owned();
    }
    let Some(file) = file else { return "?".to_owned() };
    let mut last: Vec<&str> = file.rsplit(['/', '\\']).take(3).collect();
    last.reverse();
    format!("{}:{}", last.join("/"), line.unwrap_or_default())
}

/// Le niveau demandé par `RUST_LOG` (son premier mot : `info`, `debug,gpui=warn` → `debug`).
fn level_of(spec: Option<&str>) -> LevelFilter {
    match spec.and_then(|spec| spec.split(',').next()).map(str::trim) {
        Some("error") => LevelFilter::Error,
        Some("info") => LevelFilter::Info,
        Some("debug") => LevelFilter::Debug,
        Some("trace") => LevelFilter::Trace,
        Some("off") => LevelFilter::Off,
        _ => LevelFilter::Warn,
    }
}

static JOURNAL: OnceLock<Journal> = OnceLock::new();

/// Ouvre le journal de ce lancement ; rend le chemin de son fichier (`None` : la sortie seule).
pub fn open(data_dir: &Path) -> Option<PathBuf> {
    let level = level_of(std::env::var("RUST_LOG").ok().as_deref());
    let dir = data_dir.join("logs");
    let path = dir.join("tentacle-gpui.log");
    let file = std::fs::create_dir_all(&dir)
        .ok()
        .and_then(|()| File::create(&path).ok());
    let written = file.is_some();
    let journal = JOURNAL.get_or_init(|| Journal {
        level,
        started: Instant::now(),
        file: Mutex::new(file),
    });
    if log::set_logger(journal).is_ok() {
        log::set_max_level(if level == LevelFilter::Off {
            level
        } else {
            level.max(LevelFilter::Info)
        });
    }
    written.then_some(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_nameless_error_says_where_it_was_written_and_nothing_of_the_machine() {
        assert_eq!(origin("gpui::app", Some("/x/y.rs"), Some(3)), "gpui::app");
        let built = Some("/home/quelqu-un/vendor/gpui-pre/src/app.rs");
        assert_eq!(origin("", built, Some(2972)), "gpui-pre/src/app.rs:2972");
        assert_eq!(
            origin("", Some(r"C:\b\gpui-pre\src\app.rs"), Some(7)),
            "gpui-pre/src/app.rs:7"
        );
        assert_eq!(origin("", None, None), "?");
    }

    #[test]
    fn the_level_is_the_first_word_of_rust_log() {
        assert_eq!(level_of(None), LevelFilter::Warn);
        assert_eq!(level_of(Some("info")), LevelFilter::Info);
        assert_eq!(level_of(Some("debug,gpui=warn")), LevelFilter::Debug);
        assert_eq!(level_of(Some("n'importe quoi")), LevelFilter::Warn);
    }
}
