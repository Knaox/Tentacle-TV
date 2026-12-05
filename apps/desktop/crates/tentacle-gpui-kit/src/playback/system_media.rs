//! « À l'écoute » du SYSTÈME — le CONTRAT (M-9, vague 4M) : touches média du clavier, Centre de
//! contrôle (macOS), MPRIS (Linux), SMTC (Windows). Une zone (Octave) ne parle qu'au kit : elle
//! réclame la session, dit ce qui joue et reçoit les commandes ; le lecteur (`tentacle-gpui-player`,
//! `media_session/`) porte le moyeu et les systèmes, branchés ici à son `init` (`plug`). Sans lecteur
//! branché (un banc de zone), tout est sans effet.
//!
//! ```ignore
//! if system_media::ensure(cx) {
//!     system_media::claim(Kind::Music, Box::new(|command, cx| { /* le geste */ }), cx);
//! }
//! system_media::set_now_playing(Kind::Music, NowPlaying { title, .. }, cx);
//! ```
use std::sync::OnceLock;

use gpui::App;

/// La source qui parle au système.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Video,
    Music,
}

/// Ce que le système demande.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Command {
    Play,
    Pause,
    Toggle,
    Stop,
    Next,
    Previous,
    /// Une position ABSOLUE, en millisecondes.
    Seek(f64),
    /// Avancer (positif) ou reculer (négatif), en millisecondes : touches d'avance et de recul.
    SeekBy(f64),
}

/// L'écart d'une touche d'avance ou de recul sans durée donnée par le système (10 s, comme les
/// commandes du lecteur).
pub const SKIP_MS: f64 = 10_000.0;

/// Ce qui joue : titre, « artiste » (vidéo : la série, « S01E02 »), album, pochette.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NowPlaying {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub artwork_url: Option<String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Status {
    #[default]
    Stopped,
    Playing,
    Paused,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Playback {
    pub status: Status,
    pub position_ms: f64,
    /// `None` : un flux sans durée (une ligne de temps vide plutôt qu'une barre fausse).
    pub duration_ms: Option<f64>,
    pub rate: f64,
}

impl Default for Playback {
    fn default() -> Self {
        Self {
            status: Status::Stopped,
            position_ms: 0.0,
            duration_ms: None,
            rate: 1.0,
        }
    }
}

/// Ce que « suivant », « précédent » et le saut feraient : le système grise ce qui ne mène nulle part.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Controls {
    pub next: bool,
    pub previous: bool,
    pub seek: bool,
}

/// Ce qu'une commande du système devient chez la source qui la reçoit.
pub type Handler = Box<dyn Fn(Command, &mut App)>;

/// Les points d'entrée du moyeu, posés par le lecteur.
pub struct Port {
    pub ensure: fn(&mut App) -> bool,
    pub claim: fn(Kind, Handler, &mut App),
    pub release: fn(Kind, &mut App),
    pub set_now_playing: fn(Kind, NowPlaying, &mut App),
    pub set_playback: fn(Kind, Playback, &mut App),
    pub set_controls: fn(Kind, Controls, &mut App),
}

static PORT: OnceLock<Port> = OnceLock::new();

/// Le lecteur seul l'appelle (une fois).
pub fn plug(port: Port) {
    let _ = PORT.set(port);
}

/// La session du système est prête (sinon : à redemander plus tard) ; `false` sans lecteur branché.
pub fn ensure(cx: &mut App) -> bool {
    PORT.get().is_some_and(|port| (port.ensure)(cx))
}

/// Une source réclame la session ; `handler` reçoit les commandes du système quand elle est montrée.
pub fn claim(kind: Kind, handler: Handler, cx: &mut App) {
    if let Some(port) = PORT.get() {
        (port.claim)(kind, handler, cx);
    }
}

pub fn release(kind: Kind, cx: &mut App) {
    if let Some(port) = PORT.get() {
        (port.release)(kind, cx);
    }
}

pub fn set_now_playing(kind: Kind, now: NowPlaying, cx: &mut App) {
    if let Some(port) = PORT.get() {
        (port.set_now_playing)(kind, now, cx);
    }
}

pub fn set_playback(kind: Kind, playback: Playback, cx: &mut App) {
    if let Some(port) = PORT.get() {
        (port.set_playback)(kind, playback, cx);
    }
}

pub fn set_controls(kind: Kind, controls: Controls, cx: &mut App) {
    if let Some(port) = PORT.get() {
        (port.set_controls)(kind, controls, cx);
    }
}
