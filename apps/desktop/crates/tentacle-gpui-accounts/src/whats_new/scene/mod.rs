//! LES SCÈNES de l'écran des nouveautés (J-4) — `whatsNew/scenes/` de l'ancien web, rendu par
//! GPUI : chaque nouveauté nomme sa scène (`scene` du registre du moteur), l'écran la dessine. Une
//! scène rejoue un faux morceau de l'app, de VRAIES affiches de la bibliothèque (`whatsNewMedia`)
//! et un pointeur qui clique, en boucle, dans un cadre 16:9.
//!
//! Les scènes de la 1.50 sont ici ; une scène d'avant (registre d'Electron, 1.21 → 1.40) que le
//! bureau GPUI ne dessine pas encore prend le TABLEAU commun (`generic`) : trois vraies affiches
//! qui se lèvent — jamais le cadre vide d'avant.
mod chrome;
mod faux;
mod generic;
mod stage;
mod v150_account;
mod v150_app;
mod v150_glass_direct;
mod v150_offline_list;

use std::rc::Rc;
use std::time::Duration;

use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, Task, Window, div, px};
use tentacle_client::{LibraryAnswer, LibraryIntent, WhatsNewAnswer, WhatsNewIntent, WhatsNewSceneMedia};
use tentacle_gpui_kit::{engine, theme};

use stage::{STAGE_H, STAGE_W, SceneClock, Stage, TRANSITION_MS};

/// Le dessin d'une scène à un instant.
type Draw = fn(&Stage) -> Vec<AnyElement>;

/// Une scène : ses pas (durées en millisecondes) et son dessin.
struct Spec {
    steps: &'static [u32],
    draw: Draw,
}

fn spec(scene: &str) -> Spec {
    let (steps, draw): (&'static [u32], Draw) = match scene {
        "NativeAppScene" => (v150_app::NATIVE_STEPS, v150_app::native_app),
        "RedesignScene" => (v150_app::REDESIGN_STEPS, v150_app::redesign),
        "NativeGlassScene" => (v150_glass_direct::GLASS_STEPS, v150_glass_direct::native_glass),
        "DirectJellyfinScene" => (v150_glass_direct::DIRECT_STEPS, v150_glass_direct::direct_jellyfin),
        "OfflineScene" => (v150_offline_list::OFFLINE_STEPS, v150_offline_list::offline),
        "MyListScene" => (v150_offline_list::LIST_STEPS, v150_offline_list::my_list),
        "QuietUpdatesScene" => (v150_account::QUIET_STEPS, v150_account::quiet_updates),
        "SignOutScene" => (v150_account::SIGN_OUT_STEPS, v150_account::sign_out),
        _ => (generic::STEPS, generic::tableau),
    };
    Spec { steps, draw }
}

/// Ce que l'écran garde pour ses scènes : l'horloge de la scène courante, les images et le réveil du pas
/// suivant.
pub struct SceneHost {
    clock: SceneClock,
    media: Rc<WhatsNewSceneMedia>,
    wake: Option<((u32, usize), Task<()>)>,
    _media: Option<Task<()>>,
}

impl SceneHost {
    /// Les images se demandent une fois, à l'ouverture de l'écran ; elles arrivent sous les yeux.
    pub fn new<V: 'static>(window: &mut Window, cx: &mut Context<V>, host: fn(&mut V) -> &mut SceneHost) -> Self {
        let client = engine::client(cx);
        let load = cx.spawn_in(window, async move |view, cx| {
            let media = match client.ask(LibraryIntent::WhatsNew(WhatsNewIntent::Media {})).await {
                Ok(LibraryAnswer::WhatsNew(WhatsNewAnswer::Media(media))) => *media,
                _ => return,
            };
            let _ = view.update(cx, |view, cx| {
                host(view).media = Rc::new(media);
                cx.notify();
            });
        });
        Self {
            clock: SceneClock::new(),
            media: Rc::new(WhatsNewSceneMedia::default()),
            wake: None,
            _media: Some(load),
        }
    }

    /// Une autre nouveauté : sa scène repart du début.
    pub fn restart(&mut self) {
        self.clock = SceneClock::new();
        self.wake = None;
    }

    /// La scène `scene` au REPOS, son image finale : rien ne tourne.
    pub fn still(&self, scene: &str, width: f32) -> AnyElement {
        let spec = spec(scene);
        let tick = self.clock.tick(spec.steps, true);
        self.frame(&spec, tick, true, width)
    }

    /// La scène `scene` à cet instant, à la largeur `width`. Une image par trame pendant une transition,
    /// puis un réveil au pas suivant ; rien entre deux, rien sous mouvement réduit.
    pub fn playing<V: 'static>(
        &mut self,
        scene: &str,
        width: f32,
        window: &mut Window,
        cx: &mut Context<V>,
    ) -> AnyElement {
        let spec = spec(scene);
        let reduced = tentacle_gpui_kit::device::reduced_motion() || cx.reduce_motion();
        let tick = self.clock.tick(spec.steps, reduced);
        if let Some(next) = tick.next_in {
            if tick.since < TRANSITION_MS {
                window.request_animation_frame();
            } else if self
                .wake
                .as_ref()
                .is_none_or(|(key, _)| *key != (tick.cycle, tick.step))
            {
                let task = cx.spawn_in(window, async move |view, cx| {
                    cx.background_executor().timer(next + Duration::from_millis(2)).await;
                    let _ = view.update(cx, |_, cx| cx.notify());
                });
                self.wake = Some(((tick.cycle, tick.step), task));
            }
        }
        self.frame(&spec, tick, reduced, width)
    }

    /// Le cadre 16:9 et ce que la scène y dessine.
    fn frame(&self, spec: &Spec, tick: stage::Tick, reduced: bool, width: f32) -> AnyElement {
        let stage = Stage {
            scale: width / STAGE_W,
            tick,
            steps: spec.steps,
            reduced,
            media: &self.media,
            palette: theme::palette(),
        };
        let height = px(width * STAGE_H / STAGE_W);
        div()
            .relative()
            .w(px(width))
            .h(height)
            .overflow_hidden()
            .rounded(px(14.0))
            .bg(stage.palette.surface_2)
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .w(px(width))
                    .h(height)
                    .opacity(stage.canvas_opacity())
                    .children((spec.draw)(&stage)),
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    /// Les scènes que le registre du moteur nomme pour la 1.50 (`registry.rs`).
    const V1_50: [&str; 8] = [
        "NativeAppScene",
        "RedesignScene",
        "NativeGlassScene",
        "DirectJellyfinScene",
        "OfflineScene",
        "MyListScene",
        "QuietUpdatesScene",
        "SignOutScene",
    ];

    #[test]
    fn every_1_50_scene_is_drawn_and_an_old_one_gets_the_tableau() {
        for scene in V1_50 {
            assert!(
                !std::ptr::eq(super::spec(scene).steps, super::generic::STEPS),
                "{scene}"
            );
        }
        assert!(std::ptr::eq(super::spec("OctaveScene").steps, super::generic::STEPS));
    }
}
