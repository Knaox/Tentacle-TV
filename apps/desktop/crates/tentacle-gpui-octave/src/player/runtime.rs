//! L'HÔTE AUDIO d'Octave (repris de `OctaveAudioHost`, écran Dioxus) : une entité GLOBALE, née à
//! la première entrée dans Octave (le moteur audio démarre au GESTE qui ouvre le mode, jamais
//! avant), qui donne au port audio les ORDRES du moteur Tentacle dans l'ordre reçu et rapporte au
//! moteur ce que le port fait. L'instantané, la position et la file en tirent leur état ; la
//! barre, la file et les pages l'observent. La musique continue d'une vue d'Octave à l'autre ; elle
//! s'ARRÊTE quand on quitte Octave (`OctavePlayerProvider` démonté sur le web : `dispose`).

use std::rc::Rc;
use std::time::{Duration, Instant};

use futures_channel::mpsc::{UnboundedSender, unbounded};
use futures_util::StreamExt;
use gpui::{App, AppContext, Context, Entity, Global, Subscription};
use serde_json::{Value, json};
use tentacle_gpui_kit::{engine, route};

use super::orders::command_of;
use super::state::{Position, QueueShown, Snapshot};
use crate::audio::{self, port::AudioNews, port::AudioPort};
use crate::data::door;

/// L'état du lecteur tel que l'écran le montre.
pub struct OctavePlayer {
    pub snapshot: Snapshot,
    position: Position,
    /// Quand la position a été dite : la barre glisse entre deux nouvelles.
    position_at: Instant,
    pub queue: QueueShown,
    /// La file d'attente ouverte (îlot de droite).
    pub queue_open: bool,
    /// Change quand la file change (la comparer entière coûterait à chaque nouvelle).
    pub queue_epoch: u64,
    /// Le moteur audio a démarré (sinon Octave le dit et ne joue rien).
    #[allow(dead_code)] // lu par le lecteur « en cours » (pas encore porté).
    pub available: bool,
    port: Option<Rc<dyn AudioPort>>,
    news: UnboundedSender<AudioNews>,
    _events: Subscription,
    _route: Subscription,
    _keys: Subscription,
}

/// L'écart entre l'heure dite et l'heure attendue à partir duquel c'est un saut, pas une dérive.
const DRIFT_MS: f64 = 600.0;

struct PlayerGlobal(Entity<OctavePlayer>);

impl Global for PlayerGlobal {}

/// Le lecteur d'Octave, né à la première demande (l'entrée dans le mode).
pub fn get(cx: &mut App) -> Entity<OctavePlayer> {
    if let Some(global) = cx.try_global::<PlayerGlobal>() {
        return global.0.clone();
    }
    let player = cx.new(OctavePlayer::new);
    cx.set_global(PlayerGlobal(player.clone()));
    player
}

/// Le lecteur, s'il est né (une vue hors d'Octave ne le fait pas naître).
pub fn existing(cx: &App) -> Option<Entity<OctavePlayer>> {
    cx.try_global::<PlayerGlobal>().map(|global| global.0.clone())
}

fn in_octave(path: &str) -> bool {
    path == "/octave" || path.starts_with("/octave/")
}

impl OctavePlayer {
    fn new(cx: &mut Context<Self>) -> Self {
        let (tx, mut rx) = unbounded::<AudioNews>();
        // Ce que le moteur audio dit (depuis le fil de mpv, relayé) part au moteur Tentacle, dans l'ordre.
        cx.spawn(async move |this, cx| {
            while let Some(news) = rx.next().await {
                crate::audio::bench_trace(|| {
                    let event = news.to_engine_event();
                    format!(
                        "nouvelle {} {} {} {}",
                        event["type"].as_str().unwrap_or("?"),
                        event["state"]["status"].as_str().unwrap_or(""),
                        event["state"]["positionMs"]
                            .as_f64()
                            .map_or(String::new(), |ms| format!("{ms:.0}")),
                        event["toKey"].as_str().unwrap_or("")
                    )
                });
                let client = cx.update(|cx| engine::client(cx));
                let Ok(told) = door::engine_news(&client, news.to_engine_event()).await else {
                    continue;
                };
                if this.update(cx, |player, cx| player.apply(&told, cx)).is_err() {
                    break;
                }
            }
        })
        .detach();
        let sink_tx = tx.clone();
        let sink = Rc::new(move |news: AudioNews| {
            let _ = sink_tx.unbounded_send(news);
        });
        let port = audio::create(sink, cx);
        let player = Self {
            snapshot: Snapshot::default(),
            position: Position::default(),
            position_at: Instant::now(),
            queue: QueueShown::default(),
            queue_open: false,
            queue_epoch: 0,
            available: port.is_some(),
            port,
            news: tx,
            _events: engine::on_event(cx, |player, event, cx| player.on_engine_event(event, cx)),
            // Échap ferme ce qui flotte dans Octave : le menu d'un titre, une bulle, une sélection.
            _keys: cx.observe_keystrokes(|_, event, _, cx| {
                // En sélection, Cmd/Ctrl-A choisit toute la liste (`useListSelection`).
                let keystroke = &event.keystroke;
                if keystroke.key == "a" && (keystroke.modifiers.platform || keystroke.modifiers.control) {
                    crate::components::selection::select_all_if_selecting(cx);
                    return;
                }
                if keystroke.key != "escape" {
                    return;
                }
                if crate::components::track_menu::close_any(cx)
                    || crate::components::collection_menu::close_any(cx)
                    || crate::components::keep_menu::close_any(cx)
                    || crate::components::list_toolbar::close_any(cx)
                    || crate::shell::crossfade_chip::close_any(cx)
                    || crate::components::selection::close_any(cx)
                {
                    // Ce qui flottait s'est fermé : la même frappe ne ramène pas aussi en arrière.
                    tentacle_gpui_kit::comeback::escape_spent();
                }
            }),
            _route: route::observe(cx, |player, cx| {
                if !in_octave(&route::current(cx).path) {
                    crate::shell::appearance::leave(cx);
                    player.leave(cx);
                }
            }),
        };
        if let Some(port) = player.port.clone() {
            super::attach::attach(&port, cx);
        }
        // Les touches média et « À l'écoute » du système (M-9).
        super::system_media::follow(cx);
        player
    }

    fn on_engine_event(&mut self, event: &tentacle_client::Event, cx: &mut Context<Self>) {
        let Ok(event) = serde_json::to_value(event) else { return };
        if event.get("domain").and_then(Value::as_str) != Some("octave") {
            return;
        }
        match event.get("type").and_then(Value::as_str) {
            Some("engine") => {
                if let (Some(port), Some(command)) = (self.port.as_ref(), event.get("command").and_then(command_of)) {
                    // Le nom de l'ordre et sa clé seulement : jamais l'adresse ni ses en-têtes.
                    crate::audio::bench_trace(|| {
                        let command = event.get("command").cloned().unwrap_or_default();
                        format!(
                            "ordre {} {}",
                            command["command"].as_str().unwrap_or("?"),
                            command["track"]["key"].as_str().unwrap_or("")
                        )
                    });
                    port.command(command);
                }
            }
            Some("playerChanged") => {
                if let Some(snapshot) = event.get("snapshot")
                    && self.take(Snapshot::read(snapshot), cx)
                {
                    cx.notify();
                }
            }
            Some("queueChanged") => self.reload_queue(cx),
            Some("enrichChanged") => crate::data::enrich_gestures::on_changed(&event, cx),
            _ => {}
        }
    }

    /// La coquille sait qu'une musique joue (`playback::set_music_playing`, l'`isBusy` de CEF) : vrai en
    /// lecture et pendant le chargement pour jouer (`wantsPlay`), faux à la pause, à l'arrêt, à la fin.
    fn tell_shell(&self, cx: &mut Context<Self>) {
        let playing = self.snapshot.wants_play && self.snapshot.current.is_some();
        tentacle_gpui_kit::playback::set_music_playing(cx, playing);
    }

    pub fn reload_queue(&mut self, cx: &mut Context<Self>) {
        let client = engine::client(cx);
        cx.spawn(async move |this, cx| {
            if let Ok(live) = door::live_queue(&client).await {
                let _ = this.update(cx, |player, cx| {
                    player.queue = QueueShown::read(&live);
                    player.queue_epoch += 1;
                    cx.notify();
                });
            }
        })
        .detach();
    }

    /// La réponse d'un geste ou d'une nouvelle : l'instantané et la position, tout de suite. Le moteur audio redit
    /// l'heure trois ou quatre fois par seconde : ce que l'écran sait déjà ne réveille personne.
    pub fn apply(&mut self, told: &Value, cx: &mut Context<Self>) {
        let mut news = false;
        if let Some(snapshot) = told.get("snapshot") {
            news |= self.take(Snapshot::read(snapshot), cx);
        }
        // La session du système pas encore prête : chaque nouvelle la redemande.
        news |= self.snapshot.current.is_some() && !super::system_media::claimed();
        if let Some(position) = told.get("position") {
            let expected = self.position_ms();
            let before = std::mem::replace(&mut self.position, Position::read(position));
            self.position_at = Instant::now();
            let now = self.position;
            news |= (now.duration_ms, now.running) != (before.duration_ms, before.running)
                || (self.position_ms() - expected).abs() > DRIFT_MS;
        }
        if news {
            cx.notify();
        }
    }

    /// Un instantané ; vrai s'il dit autre chose que le précédent.
    fn take(&mut self, snapshot: Snapshot, cx: &mut Context<Self>) -> bool {
        if snapshot == self.snapshot {
            return false;
        }
        self.snapshot = snapshot;
        self.tell_shell(cx);
        true
    }

    /// Le niveau RMS du son qui joue (dBFS), si le moteur audio le mesure — pour la houle (`energy.rs`).
    pub fn level(&self) -> Option<f64> {
        self.port.as_ref()?.level()
    }

    /// La position À CET INSTANT (glissée depuis la dernière nouvelle si la lecture court).
    pub fn position_ms(&self) -> f64 {
        let mut at = self.position.position_ms;
        if self.position.running {
            at += self.position_at.elapsed().as_secs_f64() * 1000.0;
        }
        match self.duration_ms() {
            Some(duration) if duration > 0.0 => at.min(duration),
            _ => at,
        }
    }

    /// Le temps d'ici la prochaine seconde du titre : l'heure affichée change alors, et n'en saute aucune.
    pub fn next_second(&self) -> Duration {
        let into = self.position_ms().rem_euclid(1000.0);
        Duration::from_millis((1000.0 - into) as u64 + 15)
    }

    pub fn duration_ms(&self) -> Option<f64> {
        self.position.duration_ms.or(self.snapshot.duration_ms)
    }

    /// La position avance-t-elle (la barre se redessine image après image) ?
    pub fn running(&self) -> bool {
        self.position.running && self.snapshot.current.is_some()
    }

    /// On quitte Octave : au bureau la musique s'arrête, le moteur la vide et les cœurs mpv sont rendus. La règle est
    /// à lui (`octave/listening`) : la musique d'un téléphone, elle, continue.
    fn leave(&mut self, cx: &mut Context<Self>) {
        if self.snapshot.current.is_none() {
            return;
        }
        let client = engine::client(cx);
        cx.spawn(async move |this, cx| {
            if let Ok(told) = door::ask(&client, json!({ "type": "musicMoment", "moment": "modeLeft" })).await {
                let _ = this.update(cx, |player, cx| player.apply(&told, cx));
            }
        })
        .detach();
    }

    /// Le canal des nouvelles du port (banc : une nouvelle simulée).
    #[allow(dead_code)]
    pub fn news(&self) -> UnboundedSender<AudioNews> {
        self.news.clone()
    }
}
