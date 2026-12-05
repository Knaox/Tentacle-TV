//! « À l'écoute » du SYSTÈME (`media_session/` de la coquille CEF) : touches média du clavier,
//! incrustation de volume et carte « lecture en cours » de Windows (SMTC), tout ce qui parle ce
//! protocole (Stream Deck, télécommande Bluetooth). Deux sources : la VIDÉO (le lecteur, ce que
//! `useSmtc` / `useDesktopMediaControls` de la page lui disent) et la MUSIQUE d'Octave ; le moyeu
//! (`hub.rs`) choisit laquelle le système montre. Les commandes du système arrivent sur un fil de
//! travail : elles passent par un canal, relu sur le fil de l'interface (jamais un appel direct).
//! Les systèmes branchés (M-9, vague 4M) : Windows SMTC (`smtc.rs`, écrit, jamais éprouvé), macOS
//! `MPRemoteCommandCenter` + `MPNowPlayingInfoCenter` (`macos.rs`), Linux MPRIS sur le bus de session
//! (`mpris.rs`). Les touches de VOLUME et de muet restent au système : jamais détournées.

mod artwork;
mod hub;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
mod macos_artwork;
#[cfg(target_os = "linux")]
mod mpris;
#[cfg(target_os = "linux")]
mod mpris_art;
#[cfg(target_os = "linux")]
mod mpris_iface;
#[cfg(windows)]
mod smtc;

use std::time::Instant;

use futures_channel::mpsc::{UnboundedSender, unbounded};
use futures_util::StreamExt as _;
use gpui::{App, Global, Window};

use hub::{Backend, Hub};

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

type Handler = Box<dyn Fn(Command, &mut App)>;

struct MediaSession {
    hub: Hub,
    video: Option<Handler>,
    music: Option<Handler>,
    clock: Instant,
    /// La pochette demandée en dernier (`artwork.rs`).
    artwork_asked: Option<String>,
}

impl Global for MediaSession {}

/// Sans système branché : le moyeu tourne à vide.
#[cfg_attr(target_os = "macos", allow(dead_code))]
struct NullBackend;

impl Backend for NullBackend {
    fn activate(&mut self) {}
    fn deactivate(&mut self) {}
    fn set_now_playing(&mut self, _: Kind, _: &NowPlaying) {}
    fn set_playback(&mut self, _: &Playback) {}
    fn set_controls(&mut self, _: &Controls) {}
}

/// Branche la session du système sur la fenêtre principale `window` (une fois par app).
pub fn install(window: &Window, cx: &mut App) {
    if !cx.has_global::<MediaSession>() {
        start(Some(window), cx);
    }
}

fn start(window: Option<&Window>, cx: &mut App) {
    let (tx, mut rx) = unbounded::<Command>();
    let backend = system_backend(window, tx);
    cx.set_global(MediaSession {
        hub: Hub::new(backend),
        video: None,
        music: None,
        clock: Instant::now(),
        artwork_asked: None,
    });
    cx.spawn(async move |cx| {
        while let Some(command) = rx.next().await {
            cx.update(|cx| dispatch(command, cx));
        }
    })
    .detach();
}

#[cfg(windows)]
fn system_backend(window: Option<&Window>, tx: UnboundedSender<Command>) -> Box<dyn Backend> {
    match window
        .and_then(crate::video::surface::WindowAnchor::of)
        .and_then(|a| smtc::SmtcBackend::open(a.hwnd(), tx))
    {
        Some(backend) => Box::new(backend),
        None => Box::new(NullBackend),
    }
}

#[cfg(target_os = "macos")]
fn system_backend(_: Option<&Window>, tx: UnboundedSender<Command>) -> Box<dyn Backend> {
    Box::new(macos::NowPlayingBackend::new(tx))
}

#[cfg(target_os = "linux")]
fn system_backend(_: Option<&Window>, tx: UnboundedSender<Command>) -> Box<dyn Backend> {
    match mpris::MprisBackend::open(tx) {
        Some(backend) => Box::new(backend),
        None => Box::new(NullBackend),
    }
}

#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
fn system_backend(_: Option<&Window>, _: UnboundedSender<Command>) -> Box<dyn Backend> {
    Box::new(NullBackend)
}

/// La session pour une source qui n'a pas de fenêtre sous la main (Octave) ; `false` : pas encore
/// (à redemander). Hors Windows le système ne demande aucune fenêtre ; sous Windows, SMTC se rattache à
/// la première fenêtre de l'app — introuvable pendant sa propre mise à jour, d'où le « pas encore ».
pub fn ensure(cx: &mut App) -> bool {
    if cx.has_global::<MediaSession>() {
        return true;
    }
    #[cfg(not(windows))]
    start(None, cx);
    #[cfg(windows)]
    if let Some(handle) = cx.windows().into_iter().next() {
        let _ = handle.update(cx, |_, window, cx| install(window, cx));
    }
    cx.has_global::<MediaSession>()
}

/// La commande va au gestionnaire de la source montrée (retiré le temps de l'appel : il peut
/// lui-même parler à la session).
fn dispatch(command: Command, cx: &mut App) {
    let Some(session) = cx.try_global::<MediaSession>() else {
        return;
    };
    let Some(kind) = session.hub.target(command) else {
        return;
    };
    let handler = {
        let session = cx.global_mut::<MediaSession>();
        match kind {
            Kind::Video => session.video.take(),
            Kind::Music => session.music.take(),
        }
    };
    let Some(handler) = handler else { return };
    handler(command, cx);
    let session = cx.global_mut::<MediaSession>();
    let slot = match kind {
        Kind::Video => &mut session.video,
        Kind::Music => &mut session.music,
    };
    // Une source relâchée pendant l'appel ne retrouve pas son gestionnaire.
    if slot.is_none() && session.hub.shown() == Some(kind) {
        *slot = Some(handler);
    }
}

fn with(cx: &mut App, act: impl FnOnce(&mut MediaSession)) {
    if cx.has_global::<MediaSession>() {
        act(cx.global_mut::<MediaSession>());
    }
}

/// Une source réclame la session ; `handler` reçoit les commandes du système quand elle est montrée.
pub fn claim(kind: Kind, handler: impl Fn(Command, &mut App) + 'static, cx: &mut App) {
    with(cx, |session| {
        match kind {
            Kind::Video => session.video = Some(Box::new(handler)),
            Kind::Music => session.music = Some(Box::new(handler)),
        }
        session.hub.claim(kind);
    });
}

pub fn release(kind: Kind, cx: &mut App) {
    with(cx, |session| {
        match kind {
            Kind::Video => session.video = None,
            Kind::Music => session.music = None,
        }
        session.hub.release(kind);
    });
}

pub fn set_now_playing(kind: Kind, now: NowPlaying, cx: &mut App) {
    let artwork = now.artwork_url.clone();
    with(cx, |session| session.hub.set_now_playing(kind, now));
    if cx.has_global::<MediaSession>() {
        artwork::want(artwork.as_deref(), cx);
    }
}

pub fn set_playback(kind: Kind, playback: Playback, cx: &mut App) {
    with(cx, |session| {
        let now_ms = session.clock.elapsed().as_secs_f64() * 1000.0;
        session.hub.set_playback(kind, playback, now_ms);
    });
}

pub fn set_controls(kind: Kind, controls: Controls, cx: &mut App) {
    with(cx, |session| session.hub.set_controls(kind, controls));
}
