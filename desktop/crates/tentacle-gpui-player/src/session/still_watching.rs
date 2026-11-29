//! « VOUS REGARDEZ ENCORE ? » (`useStillWatching`, api-client) : après un long moment de LECTURE
//! sans le moindre geste (réglage du compte), le lecteur demande ; sans réponse au bout du
//! décompte, il se met en pause. Aucune règle ici : le moteur tient le réglage, l'essai et
//! l'horloge (`stillWatchingBeat`, un battement par seconde) ; les gestes sont ses fonctions
//! pures (`still_watching_activity`, `_continue`, `_pause_now`). La séance survit à un titre
//! enchaîné ou rouvert dans la minute (`REENTRY_RESET_MS`).

use std::cell::RefCell;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use gpui::{Context, Entity, Task};
use tentacle_client::{
    Client, PlaybackAnswer, PlaybackIntent, PlaybackStillWatchingAnswer, PlaybackStillWatchingBeat,
    PlaybackStillWatchingIntent, StillWatchingPhase, StillWatchingSession,
};
use tentacle_core::playback::still_watching::{
    initial_still_watching_session, still_watching_activity, still_watching_continue, still_watching_pause_now,
};

use crate::video::Player;

/// `TICK_MS` : un battement par seconde.
const TICK: Duration = Duration::from_secs(1);
/// `REENTRY_RESET_MS` : rouvert dans la minute, le lecteur garde le temps déjà compté.
const REENTRY: Duration = Duration::from_secs(60);
/// `POINTER_MOVE_THROTTLE_MS` : le mouvement du pointeur ne compte qu'une fois par seconde.
const MOVE_THROTTLE: Duration = Duration::from_secs(1);

thread_local! {
    /// La séance du lecteur d'avant, et quand il s'est fermé.
    static LAST: RefCell<Option<(StillWatchingSession, Instant)>> = const { RefCell::new(None) };
}

/// L'heure du moteur (millisecondes depuis l'époque Unix), pour ses fonctions pures.
fn now_ms() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |elapsed| elapsed.as_secs_f64() * 1000.0)
}

/// Ce que l'encart montre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StillWatchingShown {
    /// « Vous regardez encore ? » : le temps qui reste, la durée du décompte.
    Asking { remaining_ms: f64, countdown_ms: f64 },
    /// « Lecture en pause ».
    Paused,
}

pub struct StillWatching {
    client: Client,
    player: Entity<Player>,
    session: StillWatchingSession,
    /// Le dernier battement et son heure (le décompte coule entre deux).
    beat: Option<(PlaybackStillWatchingBeat, Instant)>,
    last_move: Option<Instant>,
    /// Chaque geste local avance la génération : un battement parti avant lui ne le défait pas.
    generation: u64,
    _ticks: Task<()>,
}

impl StillWatching {
    pub fn new(client: Client, player: Entity<Player>, cx: &mut Context<Self>) -> Self {
        let session = LAST
            .with_borrow_mut(Option::take)
            .filter(|(_, closed)| closed.elapsed() <= REENTRY)
            .map_or_else(initial_still_watching_session, |(session, _)| session);
        // La copie locale du réglage s'aligne sur le compte (ce que fait un écran en se montant).
        let sync = client.clone();
        cx.spawn(async move |_, _| {
            let intent = PlaybackStillWatchingIntent::SyncStillWatching { force: None };
            let _ = sync.ask(PlaybackIntent::StillWatching(Box::new(intent))).await;
            // Bancs : l'essai des Réglages (« Essayer »), la question au bout de quelques secondes.
            #[cfg(feature = "bench")]
            if std::env::var("TENTACLE_BENCH_STILL_TRIAL").is_ok() {
                let arm = PlaybackStillWatchingIntent::ArmStillWatchingTrial;
                let _ = sync.ask(PlaybackIntent::StillWatching(Box::new(arm))).await;
            }
        })
        .detach();
        let ticks = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(TICK).await;
                let Ok((client, session, playing, generation)) = this.update(cx, |this, cx| {
                    let state = this.player.read(cx).state();
                    let playing = state.started && !state.paused && !state.buffering;
                    (this.client.clone(), this.session, playing, this.generation)
                }) else {
                    return;
                };
                let intent = PlaybackStillWatchingIntent::StillWatchingBeat {
                    session: Some(session),
                    playing,
                };
                let beat = match client.ask(PlaybackIntent::StillWatching(Box::new(intent))).await {
                    Ok(PlaybackAnswer::StillWatching(answer)) => match *answer {
                        PlaybackStillWatchingAnswer::StillWatchingBeat(beat) => beat,
                        _ => continue,
                    },
                    _ => continue,
                };
                let alive = this.update(cx, |this, cx| this.on_beat(beat, generation, cx));
                if alive.is_err() {
                    return;
                }
            }
        });
        Self {
            client,
            player,
            session,
            beat: None,
            last_move: None,
            generation: 0,
            _ticks: ticks,
        }
    }

    fn on_beat(&mut self, beat: PlaybackStillWatchingBeat, generation: u64, cx: &mut Context<Self>) {
        // Un geste arrivé pendant que le battement était au moteur l'emporte.
        if generation != self.generation {
            return;
        }
        if beat.needs_pause {
            self.player.update(cx, |player, _| player.pause());
        }
        // Trace : chaque changement de phase (et le premier battement), avec ce qui la décide.
        if beat.phase_changed || self.beat.is_none() {
            crate::video::mpv::trace::line("still", || {
                serde_json::json!({
                    "active": beat.active,
                    "phase": format!("{:?}", beat.session.phase),
                    "remaining": beat.remaining_ms,
                    "countdown": beat.countdown_ms,
                    "pause": beat.needs_pause,
                })
            });
        }
        let notify = beat.phase_changed || beat.session.phase == StillWatchingPhase::Asking;
        self.session = beat.session;
        self.beat = Some((beat, Instant::now()));
        if notify {
            cx.notify();
        }
    }

    /// Ce que l'encart montre maintenant ; `None` : rien (fonction coupée, ou lecture en cours).
    pub fn shown(&self) -> Option<StillWatchingShown> {
        let (beat, at) = self.beat.as_ref()?;
        if !beat.active {
            return None;
        }
        match self.session.phase {
            StillWatchingPhase::Watching => None,
            StillWatchingPhase::Paused => Some(StillWatchingShown::Paused),
            StillWatchingPhase::Asking => Some(StillWatchingShown::Asking {
                remaining_ms: (beat.remaining_ms - at.elapsed().as_secs_f64() * 1000.0).max(0.0),
                countdown_ms: beat.countdown_ms,
            }),
        }
    }

    fn set(&mut self, session: StillWatchingSession, cx: &mut Context<Self>) {
        self.generation += 1;
        let changed = session.phase != self.session.phase;
        self.session = session;
        if changed {
            cx.notify();
        }
    }

    /// Un geste qui prouve une présence (touche, clic, molette) — pendant la question, il y répond.
    pub fn activity(&mut self, cx: &mut Context<Self>) {
        let next = still_watching_activity(&self.session, now_ms());
        self.set(next, cx);
    }

    /// Le pointeur bouge : une présence, une fois par seconde, et seulement en lecture (pendant la
    /// question il faut pouvoir amener la souris jusqu'à « Mettre en pause »).
    pub fn moved(&mut self, cx: &mut Context<Self>) {
        if self.session.phase != StillWatchingPhase::Watching
            || self.last_move.is_some_and(|at| at.elapsed() < MOVE_THROTTLE)
        {
            return;
        }
        self.last_move = Some(Instant::now());
        self.activity(cx);
    }

    /// « Continuer ».
    pub fn keep_watching(&mut self, cx: &mut Context<Self>) {
        self.set(still_watching_continue(now_ms()), cx);
    }

    /// « Mettre en pause ».
    pub fn pause_now(&mut self, cx: &mut Context<Self>) {
        let next = still_watching_pause_now(&self.session, now_ms());
        self.set(next, cx);
        self.player.update(cx, |player, _| player.pause());
    }

    /// « Reprendre » après la pause.
    pub fn resume(&mut self, cx: &mut Context<Self>) {
        self.set(still_watching_continue(now_ms()), cx);
        self.player.update(cx, |player, _| player.play());
    }
}

impl Drop for StillWatching {
    fn drop(&mut self) {
        let session = self.session;
        LAST.with_borrow_mut(|last| *last = Some((session, Instant::now())));
    }
}
