//! LES SCÈNES de l'écran des nouveautés : chaque nouveauté nomme la sienne (`scene` du registre du moteur),
//! l'écran la dessine. Une scène rejoue un morceau de l'app, avec des films imaginaires (`art`) et un pointeur
//! qui clique, dans un cadre 16:9, dans les couleurs de ces films, en clair comme en sombre.
//!
//! La 1.60 est ici, une scène par fichier ; une nouveauté d'une version passée prend le TABLEAU commun
//! (`generic`) : ses vignettes d'alors montraient l'ancienne app.
mod art;
mod faux;
mod generic;
mod stage;
mod v160_card;
mod v160_colors;
mod v160_hall;
mod v160_player;
mod v160_rainbow;
mod v160_time;

use std::collections::HashMap;
use std::time::Duration;

use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, Task, Window, div, px};
use tentacle_gpui_kit::theme;

use stage::{CORNER, FILM_MS, STAGE_H, STAGE_W, SceneClock, Stage, TRANSITION_MS, Tick};

/// Le dessin d'une scène à un instant.
type Draw = fn(&Stage) -> Vec<AnyElement>;

/// Une scène : ses pas (durées en millisecondes), son dessin, et le pas où une vidéo joue.
struct Spec {
    steps: &'static [u32],
    /// `None` : le tableau commun.
    draw: Option<Draw>,
    plays: Option<usize>,
}

fn spec(scene: &str) -> Spec {
    let (steps, draw, plays): (&'static [u32], Draw, Option<usize>) = match scene {
        "FilmColorsScene" => (v160_colors::STEPS, v160_colors::film_colors, None),
        "OpeningCardScene" => (v160_card::STEPS, v160_card::opening_card, Some(v160_card::PLAYS)),
        "CinemaHallScene" => (v160_hall::STEPS, v160_hall::cinema_hall, Some(v160_hall::PLAYS)),
        "QuietPlayerScene" => (v160_player::STEPS, v160_player::quiet_player, Some(v160_player::PLAYS)),
        "EveningTimeScene" => (v160_time::STEPS, v160_time::evening_time, None),
        "ColorShelfScene" => (v160_rainbow::STEPS, v160_rainbow::color_shelf, None),
        _ => {
            return Spec {
                steps: generic::STEPS,
                draw: None,
                plays: None,
            };
        }
    };
    Spec {
        steps,
        draw: Some(draw),
        plays,
    }
}

impl Spec {
    /// Combien de temps le pas `step` bouge : au-delà, rien ne se redessine jusqu'au suivant.
    fn moves(&self, step: usize) -> f32 {
        if self.plays == Some(step) {
            FILM_MS + 20.0
        } else {
            TRANSITION_MS
        }
    }
}

/// Une scène qui joue : son horloge, et le réveil de son pas suivant.
struct Playing {
    clock: SceneClock,
    wake: Option<((u32, usize), Task<()>)>,
}

/// Ce que l'écran garde pour ses scènes : l'horloge de chacune de celles qui jouent.
#[derive(Default)]
pub struct SceneHost {
    playing: HashMap<&'static str, Playing>,
}

impl SceneHost {
    pub fn new<V: 'static>(cx: &mut Context<V>) -> Self {
        art::hold();
        // Quitté, l'écran rend ses images.
        cx.on_release(|_, cx| art::release(cx)).detach();
        Self::default()
    }

    /// Ces scènes repartent du début à leur prochain dessin.
    pub fn restart(&mut self, scene: &str) {
        self.playing.remove(scene);
    }

    /// La scène `scene` au REPOS : rien ne tourne. `before` : pas encore jouée, sur sa première image ; sinon sur
    /// la dernière.
    pub fn still(&self, scene: &str, width: f32, before: bool) -> AnyElement {
        let spec = spec(scene);
        let first = Tick {
            step: 0,
            since: f32::MAX,
            cycle: 0,
            next_in: None,
        };
        let waits = before && !reduced_motion();
        let tick = if waits {
            first
        } else {
            SceneClock::new().tick(spec.steps, true)
        };
        frame(scene, &spec, tick, !waits, width)
    }

    /// La scène `scene` à cet instant, à la largeur `width` ; `again` : en boucle, sinon une fois, puis au repos.
    /// Une image par trame pendant ce qui bouge, puis un réveil au pas suivant ; rien entre deux, rien sous
    /// mouvement réduit.
    pub fn playing<V: 'static>(
        &mut self,
        scene: &'static str,
        width: f32,
        again: bool,
        window: &mut Window,
        cx: &mut Context<V>,
    ) -> AnyElement {
        let spec = spec(scene);
        let live = self.playing.entry(scene).or_insert_with(|| Playing {
            clock: SceneClock::new(),
            wake: None,
        });
        let reduced = reduced_motion() || cx.reduce_motion();
        let mut tick = live.clock.tick(spec.steps, reduced);
        if !again && tick.cycle > 0 {
            tick = live.clock.tick(spec.steps, true);
        }
        if let Some(next) = tick.next_in {
            let key = (tick.cycle, tick.step);
            if tick.since < spec.moves(tick.step) {
                window.request_animation_frame();
            } else if live.wake.as_ref().is_none_or(|(known, _)| *known != key) {
                let task = cx.spawn_in(window, async move |view, cx| {
                    cx.background_executor().timer(next + Duration::from_millis(2)).await;
                    let _ = view.update(cx, |_, cx| cx.notify());
                });
                live.wake = Some((key, task));
            }
        }
        let still = tick.next_in.is_none();
        frame(scene, &spec, tick, still, width)
    }
}

fn reduced_motion() -> bool {
    tentacle_gpui_kit::device::reduced_motion()
}

/// Le cadre 16:9 et ce que la scène y dessine.
fn frame(scene: &str, spec: &Spec, tick: Tick, reduced: bool, width: f32) -> AnyElement {
    let stage = Stage {
        scale: width / STAGE_W,
        tick,
        steps: spec.steps,
        reduced,
        palette: theme::palette(),
    };
    let height = px((width * STAGE_H / STAGE_W).round());
    let drawn = match spec.draw {
        Some(draw) => draw(&stage),
        None => generic::tableau(&stage, scene),
    };
    div()
        .relative()
        .w(px(width))
        .h(height)
        .overflow_hidden()
        .rounded(px(CORNER))
        .bg(stage.palette.surface_2)
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .w(px(width))
                .h(height)
                .opacity(stage.canvas_opacity())
                .children(drawn),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::super::releases::{Audience, RELEASES, shown};
    use super::*;

    #[test]
    fn the_latest_release_has_its_own_scenes_and_the_past_ones_share_the_tableau() {
        let audience = Audience {
            is_admin: true,
            capable: &|_| true,
            traits: &["liquidGlass", "liquidGlassPlayer", "jellyfinDirect"],
        };
        for (rank, release) in RELEASES.iter().enumerate() {
            for feature in shown(release, &audience) {
                assert_eq!(spec(feature.scene).draw.is_some(), rank == 0, "{}", feature.scene);
            }
        }
    }

    #[test]
    fn a_step_where_a_film_plays_lasts_as_long_as_it() {
        for feature in RELEASES[0].features {
            let spec = spec(feature.scene());
            assert!(
                spec.steps.iter().sum::<u32>() < 11_000,
                "une scène se regarde d'un trait"
            );
            if let Some(step) = spec.plays {
                assert!(spec.steps[step] as f32 >= FILM_MS);
            }
        }
    }
}
