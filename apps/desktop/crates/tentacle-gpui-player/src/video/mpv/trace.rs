//! La TRACE du lecteur (diagnostic et bancs) : `TENTACLE_VIDEO_TRACE=<fichier>` écrit une ligne
//! JSON par fait de mpv — commandes reçues, évènements, et un RELEVÉ par seconde de lecture
//! (position, décodeur matériel, images perdues, le couple source / sortie du verdict HDR).
//! Inerte sans la variable : aucun fichier, aucun coût.
//!
//! Chaque ligne porte `t` (ms depuis l'ouverture de la trace) ET `w`, l'heure MURALE (ms depuis
//! 1970, au dixième) : deux lecteurs de deux apps se comparent à la même heure — l'écart de Watch
//! Together se mesure ainsi. `TENTACLE_VIDEO_TRACE_MS=<n>` resserre le relevé (200 pour une mesure).
//!
//! ⚠️ Jamais une adresse ni un en-tête : l'adresse d'un flux porte le jeton du compte. Les
//! commandes qui en portent (`loadfile`, `sub-add`, en-têtes HTTP) sont écrites sans elles.

use std::ffi::CStr;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

use super::ffi::{Api, mpv_handle};
use super::node::Node;

struct Trace {
    file: Mutex<File>,
    start: Instant,
}

static TRACE: OnceLock<Option<Trace>> = OnceLock::new();

fn trace() -> Option<&'static Trace> {
    TRACE
        .get_or_init(|| {
            let path = std::env::var_os("TENTACLE_VIDEO_TRACE")?;
            let file = OpenOptions::new().create(true).append(true).open(path).ok()?;
            Some(Trace {
                file: Mutex::new(file),
                start: Instant::now(),
            })
        })
        .as_ref()
}

pub fn enabled() -> bool {
    trace().is_some()
}

/// Une ligne : `kind` (qui parle) et ses champs. `fields` n'est appelée que si la trace est ouverte.
pub fn line(kind: &str, fields: impl FnOnce() -> Value) {
    let Some(trace) = trace() else { return };
    let wall = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |since| (since.as_micros() / 100) as f64 / 10.0);
    let mut row = json!({ "t": trace.start.elapsed().as_millis() as u64, "w": wall, "k": kind });
    if let (Some(row), Value::Object(fields)) = (row.as_object_mut(), fields()) {
        row.extend(fields);
    }
    if let Ok(mut file) = trace.file.lock() {
        let _ = writeln!(file, "{row}");
    }
}

/// Les propriétés dont la valeur ne s'écrit jamais (elles portent le jeton du compte).
const SECRET_PROPERTIES: &[&str] = &["http-header-fields", "stream-open-filename", "path", "filename"];

/// Une commande, sans ce qu'elle porte de secret.
pub fn command(args: &[&str]) {
    line("cmd", || {
        let shown: Vec<&str> = match args.first().copied() {
            // `loadfile <adresse> <mode> <index> <options>` : tout sauf l'adresse.
            Some("loadfile") => args
                .iter()
                .enumerate()
                .map(|(i, a)| if i == 1 { "<url>" } else { a })
                .collect(),
            Some("sub-add") => vec!["sub-add", "<url>", args.get(2).copied().unwrap_or("")],
            Some("change-list") => args.iter().take(3).copied().collect(),
            _ => args.to_vec(),
        };
        json!({ "args": shown })
    });
}

/// Une propriété écrite.
pub fn set(name: &str, value: &str) {
    line("set", || {
        let shown = if SECRET_PROPERTIES.contains(&name) {
            "<secret>"
        } else {
            value
        };
        json!({ "name": name, "value": shown })
    });
}

/// La liste des pistes, sans ce qu'elle porte de secret : genre, identifiant, langue, codec,
/// « fichier à part » et « choisie » — jamais l'adresse d'un fichier à part (elle porte le jeton).
pub fn tracks(list: &Node) -> Value {
    list.items()
        .iter()
        .map(|track| {
            json!({
                "type": track.str("type"),
                "id": track.get("id").and_then(Node::as_i64),
                "lang": track.str("lang"),
                "codec": track.str("codec"),
                "external": track.flag("external").unwrap_or(false),
                "selected": track.flag("selected").unwrap_or(false),
            })
        })
        .collect()
}

/// Les propriétés du relevé : lues en texte, telles que mpv les dit.
const SNAPSHOT: &[&str] = &[
    "time-pos",
    // L'horloge du SON (celle qu'on entend, lisse) : `time-pos` avance par sauts d'une image.
    "audio-pts",
    "pause",
    "core-idle",
    "speed",
    "seeking",
    "paused-for-cache",
    "hwdec-current",
    "current-vo",
    "current-ao",
    "frame-drop-count",
    "decoder-frame-drop-count",
    "vo-delayed-frame-count",
    "mistimed-frame-count",
    "estimated-vf-fps",
    "container-fps",
    "display-fps",
    "avsync",
    "video-params/gamma",
    "video-params/primaries",
    "video-params/sig-peak",
    "video-target-params/gamma",
    "video-target-params/primaries",
    "video-target-params/max-luma",
    "demuxer-cache-duration",
    "cache-used",
];

/// Le relevé ne part qu'une fois par seconde (ou par `TENTACLE_VIDEO_TRACE_MS`), sur le fil
/// d'évènements de mpv.
pub struct Snapshots {
    last: Option<Instant>,
    every: Duration,
}

impl Snapshots {
    pub fn new() -> Self {
        let every = std::env::var("TENTACLE_VIDEO_TRACE_MS")
            .ok()
            .and_then(|text| text.parse::<u64>().ok())
            .map_or(Duration::from_secs(1), |ms| Duration::from_millis(ms.clamp(50, 10_000)));
        Self { last: None, every }
    }

    /// Un relevé, s'il est dû. Lecture SYNCHRONE des propriétés : permise sur ce fil (jamais
    /// sur celui de l'interface).
    pub fn tick(&mut self, api: &Api, handle: *mut mpv_handle) {
        if !enabled() || self.last.is_some_and(|t| t.elapsed() < self.every) {
            return;
        }
        self.last = Some(Instant::now());
        line("snap", || {
            let mut out = serde_json::Map::new();
            for name in SNAPSHOT {
                let Ok(c_name) = std::ffi::CString::new(*name) else {
                    continue;
                };
                // SAFETY : `handle` est vivant tant que le fil d'évènements tourne (rejoint avant
                // la destruction) ; la chaîne rendue est recopiée puis libérée par `mpv_free`.
                let text = unsafe {
                    let p = (api.get_property_string)(handle, c_name.as_ptr());
                    if p.is_null() {
                        continue;
                    }
                    let text = CStr::from_ptr(p).to_string_lossy().into_owned();
                    (api.free)(p.cast());
                    text
                };
                out.insert((*name).to_owned(), Value::String(text));
            }
            Value::Object(out)
        });
    }
}
