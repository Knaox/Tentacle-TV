//! Les GESTES du lecteur de bande-annonce : boutons, touches, pointeur. Chacun passe par le lecteur
//! (`video::Player`) ; les règles viennent de la scène du lecteur (`stage/actions.rs` › `skip_target`,
//! `stage/input.rs` › `bar_fraction`, `stage/sound.rs` : le son gardé) ou de `keys.rs`.

use std::time::{Duration, Instant};

use gpui::{
    ClickEvent, Context, DispatchPhase, IntoElement, KeyDownEvent, MouseButton, MouseMoveEvent, MouseUpEvent, Styled,
    WeakEntity, Window, canvas,
};
use tentacle_gpui_kit::route;

use super::keys::{KeyIntent, key_intent, replays_from_start, stepped_volume};
use super::stage::TrailerStage;
use crate::chrome::flash::{SKIP_BADGE, accumulate};
use crate::chrome::tokens::HIDE_AFTER;
use crate::chrome::volume::volume_at;
use crate::contract::SeekMode;
use crate::stage::actions::skip_target;
use crate::stage::input::bar_fraction;
use crate::stage::sound::{save_muted, save_volume};

/// Le curseur du volume se montre ce temps après un pas au clavier.
pub(crate) const VOLUME_NUDGE: Duration = Duration::from_millis(1500);

impl TrailerStage {
    /// Un geste : les commandes paraissent, et s'effacent 3 s après le DERNIER, en lecture.
    pub(crate) fn wake(&mut self, cx: &mut Context<Self>) {
        let now = Instant::now();
        self.last_activity = now;
        self.cursor_hide_pending = false;
        if self.chrome.presence.set(true, now) {
            cx.notify();
        }
        if self.hide_armed {
            return;
        }
        self.hide_armed = true;
        cx.spawn(async move |this, cx| {
            loop {
                let Ok(Some(wait)) = this.update(cx, |stage, cx| stage.hide_due(cx)) else {
                    return;
                };
                cx.background_executor().timer(wait).await;
            }
        })
        .detach();
    }

    fn hide_due(&mut self, cx: &mut Context<Self>) -> Option<Duration> {
        let now = Instant::now();
        let idle = now.saturating_duration_since(self.last_activity);
        if idle < HIDE_AFTER {
            return Some(HIDE_AFTER - idle);
        }
        self.hide_armed = false;
        // Jamais pendant un glisser ni en pause : les commandes restent.
        let playing = !self.player.read(cx).state().paused;
        let busy = self.chrome.scrub.is_some() || self.chrome.volume_drag;
        if playing && !busy && self.chrome.presence.set(false, now) {
            self.chrome.hover = None;
            self.chrome.volume_open = false;
            self.cursor_hide_pending = true;
            cx.notify();
        }
        None
    }

    pub(crate) fn toggle_pause(&mut self, cx: &mut Context<Self>) {
        let state = self.player.read(cx).state();
        let (paused, position, duration) = (state.paused, state.position_seconds, state.duration_seconds);
        self.player.update(cx, |player, _| {
            if !paused {
                return player.pause();
            }
            // Arrivée au bout, elle repart du début (mpv tient la dernière image, en pause).
            if replays_from_start(position, duration) {
                player.seek(0.0, SeekMode::Exact);
            }
            player.play();
        });
    }

    /// Reculer ou avancer de `delta` secondes, dans les bornes de la vidéo ; la pilule de saut du
    /// lecteur se cumule dans un même sens.
    pub(crate) fn skip_by(&mut self, delta: f64, cx: &mut Context<Self>) {
        let player = self.player.read(cx);
        let state = player.state();
        let Some(target) = skip_target(
            player.seek_target(),
            state.position_seconds,
            delta,
            state.duration_seconds,
        ) else {
            return;
        };
        self.player.update(cx, |player, _| player.seek(target, SeekMode::Exact));
        let now = Instant::now();
        let shown = self
            .chrome
            .skip
            .filter(|(_, at)| now.saturating_duration_since(*at) < SKIP_BADGE)
            .map(|(total, _)| total);
        self.chrome.skip = Some((accumulate(shown, delta), now));
        self.wake(cx);
        cx.notify();
    }

    /// La sourdine, gardée sur l'appareil comme celle du lecteur.
    pub(crate) fn toggle_mute(&mut self, cx: &mut Context<Self>) {
        let muted = self.player.read(cx).state().muted;
        self.player.update(cx, |player, _| player.set_muted(!muted));
        save_muted(!muted, cx);
    }

    /// Le volume, de 0 à 1 ; le monter rétablit le son. Gardé pour la suite.
    pub(crate) fn set_volume(&mut self, volume: f64, cx: &mut Context<Self>) {
        let muted = self.player.read(cx).state().muted;
        self.player.update(cx, |player, _| {
            player.set_volume(volume);
            if muted && volume > 0.0 {
                player.set_muted(false);
            }
        });
        save_volume(volume, cx);
        if muted && volume > 0.0 {
            save_muted(false, cx);
        }
    }

    /// Un pas du clavier : depuis le volume ENTENDU (zéro s'il est coupé), le curseur montré.
    fn step_volume(&mut self, step: f64, cx: &mut Context<Self>) {
        let state = self.player.read(cx).state();
        let heard = if state.muted { 0.0 } else { state.volume };
        self.set_volume(stepped_volume(heard, step), cx);
        self.volume_nudged = Some(Instant::now());
        self.wake(cx);
        let nudge = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(VOLUME_NUDGE).await;
            let _ = this.update(cx, |_, cx| cx.notify());
        });
        nudge.detach();
    }

    pub(crate) fn toggle_fullscreen(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Pris ici : la sortie le rendra ; quitté ici : il n'y a plus rien à rendre.
        self.took_fullscreen = !window.is_fullscreen();
        window.toggle_fullscreen();
        cx.notify();
    }

    /// Fermer : le plein écran pris ici est rendu, puis la page d'où l'on vient (la fiche).
    pub(crate) fn leave(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.took_fullscreen && window.is_fullscreen() {
            window.toggle_fullscreen();
        }
        self.took_fullscreen = false;
        cx.defer(|cx| {
            if !route::back(cx) {
                route::replace("/", cx);
            }
        });
    }

    pub(crate) fn on_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let modifiers = event.keystroke.modifiers;
        if modifiers.platform || modifiers.control || modifiers.alt {
            return;
        }
        let Some(intent) = key_intent(event.keystroke.key.as_str()) else {
            return;
        };
        let playing = self.shown == super::stage::Shown::Playing;
        match intent {
            KeyIntent::Escape if window.is_fullscreen() => self.toggle_fullscreen(window, cx),
            KeyIntent::Escape => self.leave(window, cx),
            KeyIntent::Fullscreen => self.toggle_fullscreen(window, cx),
            // Sans vidéo au lecteur, les gestes de lecture n'ont rien à faire.
            _ if !playing => return,
            KeyIntent::TogglePause => self.toggle_pause(cx),
            KeyIntent::Skip(delta) => self.skip_by(delta, cx),
            KeyIntent::Volume(step) => self.step_volume(step, cx),
            KeyIntent::ToggleMute => self.toggle_mute(cx),
        }
        self.wake(cx);
        cx.stop_propagation();
    }

    /// Le pointeur bouge : les commandes paraissent ; un glisser de la barre ou du volume suit.
    pub(crate) fn on_mouse_move(&mut self, event: &MouseMoveEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.wake(cx);
        if self.chrome.scrub.is_some() {
            self.scrub_to(bar_fraction(event.position.x, window.viewport_size().width), cx);
        }
        if self.chrome.volume_drag {
            let volume = volume_at(event.position.x, self.chrome.volume_bounds.get());
            self.set_volume(volume, cx);
        }
    }

    pub(crate) fn on_mouse_up(&mut self, cx: &mut Context<Self>) {
        self.end_scrub(cx);
        if self.chrome.volume_drag {
            self.chrome.volume_drag = false;
            cx.notify();
        }
    }

    /// Un clic sur l'image : lecture / pause ; le double clic bascule aussi le plein écran.
    pub(crate) fn on_surface_click(&mut self, event: &ClickEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.toggle_pause(cx);
        if event.click_count() == 2 {
            self.toggle_fullscreen(window, cx);
        }
    }

    /// Le glisser de la barre commence : la vidéo se met en pause le temps du geste.
    pub(crate) fn begin_scrub(&mut self, fraction: f32, cx: &mut Context<Self>) {
        let state = self.player.read(cx).state();
        let Some(duration) = state.duration_seconds.filter(|duration| *duration > 0.0) else {
            return;
        };
        let was_playing = !state.paused;
        if was_playing {
            // La pause du glisser et la reprise à la levée ne sont pas des gestes : pas de témoin.
            let now = Instant::now();
            self.chrome.flash_rule.arm(now);
            self.chrome.flash_rule.arm(now);
        }
        self.chrome.scrub = Some((fraction, was_playing));
        self.player.update(cx, |player, _| {
            if was_playing {
                player.pause();
            }
            player.seek(f64::from(fraction) * duration, SeekMode::Fast);
        });
        cx.notify();
    }

    fn scrub_to(&mut self, fraction: f32, cx: &mut Context<Self>) {
        let Some((_, was_playing)) = self.chrome.scrub else {
            return;
        };
        let duration = self.player.read(cx).state().duration_seconds.unwrap_or(0.0);
        self.chrome.scrub = Some((fraction, was_playing));
        self.player.update(cx, |player, _| {
            player.seek(f64::from(fraction) * duration, SeekMode::Fast)
        });
        cx.notify();
    }

    /// Le doigt est levé : le saut exact, et la lecture reprend si elle jouait.
    fn end_scrub(&mut self, cx: &mut Context<Self>) {
        let Some((fraction, was_playing)) = self.chrome.scrub.take() else {
            return;
        };
        let duration = self.player.read(cx).state().duration_seconds.unwrap_or(0.0);
        self.player.update(cx, |player, _| {
            player.seek(f64::from(fraction) * duration, SeekMode::Exact);
            if was_playing {
                player.play();
            }
        });
        cx.notify();
    }
}

/// Le pointeur de toute la fenêtre : un geste réveille les commandes, un glisser se suit même hors
/// de la barre ou du curseur (les écoutes d'un élément se taisent sous une forme qui occulte).
pub(crate) fn pointer_watch(stage: WeakEntity<TrailerStage>) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |_, (), window, _| {
            let on_move = stage.clone();
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                if phase == DispatchPhase::Capture {
                    let _ = on_move.update(cx, |stage, cx| stage.on_mouse_move(event, window, cx));
                }
            });
            let on_up = stage.clone();
            window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                if phase == DispatchPhase::Capture && event.button == MouseButton::Left {
                    let _ = on_up.update(cx, |stage, cx| stage.on_mouse_up(cx));
                }
            });
        },
    )
    .absolute()
    .size_full()
}
