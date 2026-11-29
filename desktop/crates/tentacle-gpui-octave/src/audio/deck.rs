//! Une PLATINE du moteur audio du bureau : un cœur mpv (né à la première
//! écoute, détruit quand la musique s'arrête pour de bon) et ce qu'il dit de
//! lui. Le moteur en tient DEUX : la platine courante, et celle du titre qui
//! arrive pendant une « transition douce ».

use crate::audio::port::AudioSource;

use super::control::MpvControl;

#[derive(Default)]
pub struct Deck {
    /// Le cœur mpv ; `None` : pas encore né, ou relâché.
    pub core: Option<Box<dyn MpvControl>>,
    /// Les clés des titres de la liste de mpv, dans l'ordre (le courant, puis le préchargé).
    pub keys: Vec<String>,
    /// La source du titre courant (pour le rouvrir après un cœur relâché en pause).
    pub source: Option<AudioSource>,
    /// Les en-têtes posés dans mpv (ceux du titre en cours).
    pub headers: Vec<(String, String)>,
    /// Le suivant aux en-têtes différents : hors de la liste de mpv, ouvert à la fin du titre.
    pub held: Option<(String, AudioSource)>,
    pub position_ms: f64,
    pub duration_ms: Option<f64>,
    pub paused: bool,
    pub buffering: bool,
    pub idle: bool,
    pub last_report_ms: f64,
}

impl Deck {
    pub fn idle() -> Self {
        Self {
            idle: true,
            ..Self::default()
        }
    }

    pub fn status(&self) -> &'static str {
        if self.idle {
            "idle"
        } else if self.buffering {
            "buffering"
        } else if self.paused {
            "paused"
        } else {
            "playing"
        }
    }

    pub fn command(&self, args: &[&str]) {
        if let Some(core) = &self.core {
            core.command(0, args);
        }
    }

    pub fn set(&self, name: &str, value: &str) {
        if let Some(core) = &self.core {
            core.set(name, value);
        }
    }

    /// Le niveau RMS du son de cette platine (dBFS), si elle JOUE (`audio/level.rs`).
    pub fn level(&self) -> Option<f64> {
        if self.status() != "playing" {
            return None;
        }
        let raw = self.core.as_ref()?.get(&super::level::property());
        super::level::parse(raw.as_deref())
    }

    /// Le volume de CETTE platine (0 à 1) : mpv le compte de 0 à 100.
    pub fn set_volume(&self, volume: f64) {
        self.set("volume", &format!("{:.1}", volume.clamp(0.0, 1.0) * 100.0));
    }

    /// Pose les en-têtes de cette source dans SON cœur (l'option est globale au cœur, jamais partagée).
    pub fn set_headers(&mut self, source: &AudioSource) {
        self.headers = source.headers.clone();
        self.command(&["change-list", "http-header-fields", "clr", ""]);
        for (name, value) in &source.headers {
            // Jamais l'écriture de la liste entière : elle se coupe aux virgules.
            self.command(&[
                "change-list",
                "http-header-fields",
                "append",
                &format!("{name}: {value}"),
            ]);
        }
    }

    /// Ouvre ce titre, seul dans la liste de mpv, à `start_ms`.
    pub fn open(&mut self, key: String, source: &AudioSource, start_ms: f64) {
        self.set_headers(source);
        self.keys = vec![key];
        self.source = Some(source.clone());
        self.held = None;
        self.idle = false;
        self.position_ms = start_ms;
        self.duration_ms = None;
        let start = format!("start={}", start_ms / 1000.0);
        self.command(&["loadfile", &source.url, "replace", "-1", &start]);
    }

    /// Plus rien dans cette platine (son cœur reste : c'est le moteur qui le relâche).
    pub fn clear(&mut self) {
        self.command(&["stop"]);
        let core = self.core.take();
        *self = Self::idle();
        self.core = core;
    }
}
