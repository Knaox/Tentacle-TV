//! Les deux interfaces MPRIS 2.2 (`org.mpris.MediaPlayer2` et `….Player`) que `mpris.rs` sert sur
//! le bus de session. Les méthodes n'envoient QUE la commande au moyeu (fil de l'interface) ; les
//! propriétés lisent ce que le moyeu a posé (`Shown`). Unités MPRIS : microsecondes.

use std::collections::HashMap;
use std::time::Instant;

use futures_channel::mpsc::UnboundedSender;
use zbus::interface;
use zbus::object_server::SignalEmitter;
use zbus::zvariant::{ObjectPath, OwnedValue, Value};

use super::{Command, Controls, NowPlaying, Playback, Status};

pub(super) const PATH: &str = "/org/mpris/MediaPlayer2";

/// Ce que le système montre ; `track` change à chaque titre (son `mpris:trackid`).
#[derive(Clone, Default, PartialEq)]
pub(super) struct Shown {
    pub now: Option<NowPlaying>,
    pub track: u64,
    pub playback: Playback,
    pub controls: Controls,
    /// La pochette écrite sur le disque (`file://…`, `mpris_art.rs`) : jamais l'adresse d'origine,
    /// qui peut porter un jeton.
    pub art_url: Option<String>,
}

pub(super) struct Root;

#[interface(name = "org.mpris.MediaPlayer2")]
impl Root {
    fn raise(&self) {}

    fn quit(&self) {}

    #[zbus(property)]
    fn can_quit(&self) -> bool {
        false
    }

    #[zbus(property)]
    fn can_raise(&self) -> bool {
        false
    }

    #[zbus(property)]
    fn has_track_list(&self) -> bool {
        false
    }

    #[zbus(property)]
    fn identity(&self) -> String {
        "Tentacle TV".to_owned()
    }

    /// Le `.desktop` du paquet `.deb` (`packaging/linux/deb.sh`) : l'icône du widget.
    #[zbus(property)]
    fn desktop_entry(&self) -> String {
        "tentacle-tv".to_owned()
    }

    #[zbus(property)]
    fn supported_uri_schemes(&self) -> Vec<String> {
        Vec::new()
    }

    #[zbus(property)]
    fn supported_mime_types(&self) -> Vec<String> {
        Vec::new()
    }
}

pub(super) struct Player {
    tx: UnboundedSender<Command>,
    pub active: bool,
    pub shown: Shown,
    /// Quand la position de `shown.playback` a été donnée (la position se lit extrapolée).
    at: Instant,
}

impl Player {
    pub(super) fn new(tx: UnboundedSender<Command>) -> Self {
        Self {
            tx,
            active: false,
            shown: Shown::default(),
            at: Instant::now(),
        }
    }

    fn send(&self, command: Command) {
        if self.active {
            let _ = self.tx.unbounded_send(command);
        }
    }

    pub(super) fn now_url(&self) -> Option<&str> {
        self.shown.now.as_ref()?.artwork_url.as_deref()
    }

    pub(super) fn set_now(&mut self, now: NowPlaying) {
        if self.shown.now.as_ref() != Some(&now) {
            if self.shown.now.as_ref().map(|n| &n.artwork_url) != Some(&now.artwork_url) {
                self.shown.art_url = None;
            }
            self.shown.track += 1;
            self.shown.now = Some(now);
        }
    }

    /// Pose l'état ; rend la position (µs) quand c'est un SAUT (même état, position reposée par
    /// le moyeu : il ne la repose que si elle s'écarte de ce que le système extrapole).
    pub(super) fn set_playback(&mut self, playback: Playback) -> Option<i64> {
        let previous = &self.shown.playback;
        let jumped = previous.status == playback.status
            && previous.rate == playback.rate
            && previous.duration_ms == playback.duration_ms;
        self.shown.playback = playback;
        self.at = Instant::now();
        jumped.then(|| micros(playback.position_ms))
    }

    fn position_ms(&self) -> f64 {
        let playback = &self.shown.playback;
        let mut ms = playback.position_ms;
        if playback.status == Status::Playing {
            ms += self.at.elapsed().as_secs_f64() * 1000.0 * playback.rate;
        }
        match playback.duration_ms {
            Some(duration) => ms.clamp(0.0, duration),
            None => ms.max(0.0),
        }
    }
}

fn micros(ms: f64) -> i64 {
    (ms.max(0.0) * 1000.0) as i64
}

fn value(v: Value<'_>) -> Option<OwnedValue> {
    OwnedValue::try_from(v).ok()
}

#[interface(name = "org.mpris.MediaPlayer2.Player")]
impl Player {
    fn next(&self) {
        self.send(Command::Next);
    }

    fn previous(&self) {
        self.send(Command::Previous);
    }

    fn pause(&self) {
        self.send(Command::Pause);
    }

    fn play_pause(&self) {
        self.send(Command::Toggle);
    }

    fn stop(&self) {
        self.send(Command::Stop);
    }

    fn play(&self) {
        self.send(Command::Play);
    }

    /// Un écart RELATIF en microsecondes (touches d'avance et de recul de Plasma).
    fn seek(&self, offset: i64) {
        self.send(Command::SeekBy(offset as f64 / 1000.0));
    }

    fn set_position(&self, _track_id: ObjectPath<'_>, position: i64) {
        self.send(Command::Seek(position as f64 / 1000.0));
    }

    fn open_uri(&self, _uri: String) {}

    #[zbus(signal)]
    pub(super) async fn seeked(emitter: &SignalEmitter<'_>, position: i64) -> zbus::Result<()>;

    #[zbus(property)]
    fn playback_status(&self) -> String {
        match (self.active, self.shown.playback.status) {
            (true, Status::Playing) => "Playing",
            (true, Status::Paused) => "Paused",
            _ => "Stopped",
        }
        .to_owned()
    }

    #[zbus(property)]
    fn rate(&self) -> f64 {
        self.shown.playback.rate
    }

    #[zbus(property)]
    fn minimum_rate(&self) -> f64 {
        1.0
    }

    #[zbus(property)]
    fn maximum_rate(&self) -> f64 {
        1.0
    }

    #[zbus(property)]
    fn metadata(&self) -> HashMap<String, OwnedValue> {
        let mut map = HashMap::new();
        let Some(now) = &self.shown.now else { return map };
        let track = format!("/org/tentacle/track/{}", self.shown.track);
        if let Ok(path) = ObjectPath::try_from(track) {
            map.extend(value(Value::from(path)).map(|v| ("mpris:trackid".to_owned(), v)));
        }
        map.extend(value(Value::from(now.title.clone())).map(|v| ("xesam:title".to_owned(), v)));
        if !now.artist.is_empty() {
            map.extend(value(Value::from(vec![now.artist.clone()])).map(|v| ("xesam:artist".to_owned(), v)));
        }
        if !now.album.is_empty() {
            map.extend(value(Value::from(now.album.clone())).map(|v| ("xesam:album".to_owned(), v)));
        }
        if let Some(duration) = self.shown.playback.duration_ms.filter(|d| *d > 0.0) {
            map.extend(value(Value::from(micros(duration))).map(|v| ("mpris:length".to_owned(), v)));
        }
        if let Some(art) = &self.shown.art_url {
            map.extend(value(Value::from(art.clone())).map(|v| ("mpris:artUrl".to_owned(), v)));
        }
        map
    }

    #[zbus(property)]
    fn volume(&self) -> f64 {
        1.0
    }

    /// Lue à la demande (jamais signalée, comme le veut MPRIS) : extrapolée depuis la dernière nouvelle.
    #[zbus(property(emits_changed_signal = "false"))]
    fn position(&self) -> i64 {
        micros(self.position_ms())
    }

    #[zbus(property)]
    fn can_go_next(&self) -> bool {
        self.active && self.shown.controls.next
    }

    #[zbus(property)]
    fn can_go_previous(&self) -> bool {
        self.active && self.shown.controls.previous
    }

    #[zbus(property)]
    fn can_play(&self) -> bool {
        self.active
    }

    #[zbus(property)]
    fn can_pause(&self) -> bool {
        self.active
    }

    #[zbus(property)]
    fn can_seek(&self) -> bool {
        self.active && self.shown.controls.seek
    }

    #[zbus(property(emits_changed_signal = "const"))]
    fn can_control(&self) -> bool {
        true
    }
}
