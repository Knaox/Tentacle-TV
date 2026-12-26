//! UNE LECTURE QUI ATTEND, commencée : un saut loin dans un flux que le serveur prépare, un réseau qui cale, le même
//! titre rouvert (qualité, piste, version, coupure). La dernière image reste, et c'est la barre qui dit l'attente :
//! une lueur respire devant la position. Commandes effacées, elle paraît seule, à sa place. Rien ne tourne.

use std::time::{Duration, Instant};

use gpui::{AnyElement, Context, IntoElement, ParentElement, SharedString, Styled, Window, div, px};
use tentacle_client::PlayerOpening;
use tentacle_gpui_kit::motion::spring::Clock;
use tentacle_gpui_kit::{bench, device, t};

use super::PlayerStage;
use super::wait::{QUIET, smooth};
use crate::chrome::timeline::{Timeline, timeline};
use crate::chrome::tokens::{EDGE, INLINE, ROUND, ROW_GAP, fg, panel_bottom};
use crate::chrome::track::Track;
use crate::chrome::{View, chapters, scrim};

/// La lueur paraît et s'en va en ce temps (secondes).
const FADE: f32 = 0.24;
/// Un souffle (secondes) : le même que celui de l'ouverture.
const BREATH: f32 = 2.2;
const TELL: Duration = Duration::from_secs(3);
const HELP: Duration = Duration::from_secs(10);

#[derive(Default)]
pub(crate) struct Stall {
    since: Option<Instant>,
    clock: Clock,
    level: f32,
    /// Le titre se rouvre (sinon, il attend des données).
    reopening: bool,
}

impl Stall {
    /// La présence de la lueur, son souffle.
    pub fn light(&self, now: Instant) -> (f32, f32) {
        let age = self
            .since
            .map_or(0.0, |since| now.saturating_duration_since(since).as_secs_f32());
        let phase = (age / BREATH).fract() * std::f32::consts::TAU;
        let breath = if device::reduced_motion() {
            0.5
        } else {
            0.5 - 0.5 * phase.cos()
        };
        (smooth(self.level), breath)
    }

    /// Un pas : `waits`, la lecture attend. Rend vrai tant qu'il faut redessiner.
    pub(crate) fn step(&mut self, waits: bool, now: Instant) -> bool {
        let dt = self.clock.tick(now);
        if !waits {
            self.since = None;
        } else if self.since.is_none() {
            self.since = Some(now);
        }
        let long = self
            .since
            .is_some_and(|since| now.saturating_duration_since(since) >= QUIET);
        let to = if long { 1.0 } else { 0.0 };
        self.level += (to - self.level).clamp(-dt / FADE, dt / FADE);
        waits || self.level > 0.0
    }

    fn lasts(&self, now: Instant, span: Duration) -> bool {
        self.since
            .is_some_and(|since| now.saturating_duration_since(since) >= span)
    }
}

impl PlayerStage {
    /// À chaque rendu : la lecture attend-elle ? `reopening` : elle se rouvre, sa dernière image tenue à l'écran.
    pub(crate) fn follow_stall(&mut self, reopening: bool, now: Instant, window: &mut Window, cx: &mut Context<Self>) {
        let hungry = self.playing.as_ref().is_some_and(|playing| {
            let state = playing.player.read(cx).state();
            // Un autre flux se négocie (qualité, piste) : celui d'avant joue encore, la barre dit déjà qu'on attend.
            let asked = playing.session.read(cx).opening() == PlayerOpening::Pending;
            state.started && (state.buffering || state.seeking || asked)
        });
        // Le flux est perdu et la panne le tait : on attend que le serveur revienne.
        let hungry = hungry || (self.playing.as_ref()).is_some_and(|playing| playing.session.read(cx).state.silenced);
        self.stall.reopening = reopening;
        if self.stall.step(reopening || hungry, now) {
            window.request_animation_frame();
        }
    }

    /// Commandes effacées : la barre seule, à sa place, sur le voile du pied ; et, à toute heure, la phrase puis les
    /// gestes d'une attente longue, au-dessus d'elle.
    pub(crate) fn lone_bar(&self, view: &View, now: Instant, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let light = self.stall.light(now);
        if light.0 <= 0.0 {
            return Vec::new();
        }
        let mut layers = Vec::new();
        let alone = light.0 * (1.0 - self.chrome.presence.level(now, 0));
        // La barre de l'attente est encore là : elle porte la lueur elle-même.
        if alone > 0.0 && self.passage.landing.is_none() {
            let width = view.size.width - INLINE * 2.0;
            let bar = timeline(Timeline {
                width,
                track: Track {
                    progress: view.progress(None),
                    buffered: view.buffered,
                    notches: chapters::notches(&self.film.chapters, view.duration, f32::from(width)),
                    ..Track::default()
                },
                waits: (1.0, light.1),
                ..Timeline::default()
            });
            layers.push(scrim::bottom(view.size.height, alone * 0.8).into_any_element());
            layers.push(
                div()
                    .absolute()
                    .left(INLINE)
                    .right(INLINE)
                    .bottom(EDGE + ROUND + ROW_GAP)
                    .opacity(alone)
                    .child(bar)
                    .children(bench::probe("player.lone-bar"))
                    .into_any_element(),
            );
        }
        if self.stall.lasts(now, TELL) {
            let phrase: SharedString = match self.stall.reopening {
                true if self.is_prepared(cx) => t!("player:chrome.wait.preparingNext"),
                true => t!("player:chrome.wait.opening"),
                false => t!("player:chrome.wait.next"),
            }
            .into();
            let actions = if self.stall.lasts(now, HELP) {
                self.wait_actions(cx)
            } else {
                Vec::new()
            };
            layers.push(
                div()
                    .absolute()
                    .left(INLINE)
                    .bottom(panel_bottom() + px(14.0))
                    .flex()
                    .items_center()
                    .gap(px(14.0))
                    .opacity(light.0)
                    .child(
                        div()
                            .relative()
                            .rounded(px(18.0))
                            .shadow(scrim::halo())
                            .text_size(px(17.0))
                            .line_height(px(24.0))
                            .text_color(fg())
                            .child(phrase)
                            .children(bench::probe("player.waiting-phrase")),
                    )
                    .children(actions)
                    .into_any_element(),
            );
        }
        layers
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_wait_shows_nothing_and_a_long_one_lights_the_bar() {
        let (mut stall, start) = (Stall::default(), Instant::now());
        let at = |ms: u64| start + Duration::from_millis(ms);
        for ms in (0..390).step_by(16) {
            assert!(stall.step(true, at(ms)));
            assert_eq!(stall.level, 0.0, "{ms}");
        }
        for ms in (400..900).step_by(16) {
            stall.step(true, at(ms));
        }
        assert!(stall.level > 0.99);
        // Les données sont là : la lueur s'en va, puis plus rien ne se redessine.
        let last = (900..1_500).step_by(16).map(|ms| stall.step(false, at(ms))).last();
        assert_eq!(last, Some(false));
    }
}
