//! LE DÉCOR de la scène : le grand décor du titre montré, d'un bord à l'autre de la fenêtre et sous la
//! colonne. Un titre choisi : son image attend d'être décodée, puis fond par-dessus la précédente,
//! restée pleine. Celle qui TOURNE se resserre lentement (1,06 → 1 en 8 s) ; celle qu'on a choisie à la main
//! paraît à sa place, sans rien d'autre. L'horloge ne bat que pendant une attente, un fondu ou ce mouvement ; lui se
//! joue dans la scène (`mover`) : trente fois par seconde, il redessinait l'accueil entier.
use std::time::{Duration, Instant};

use gpui::{
    AnyElement, AnyWindowHandle, Context, EntityId, Pixels, SceneMove, SharedString, Size, Task, Window, div,
    prelude::*,
};
use tentacle_gpui_kit::images::{self, ImageBox, Placeholder};
use tentacle_gpui_kit::motion::billboard::timing::TICK;
use tentacle_gpui_kit::motion::depth;
use tentacle_gpui_kit::motion::mover::{self, mover};
use tentacle_gpui_kit::theme;

use super::glow::{Lights, SIDE};
use super::shot::Shot;
use super::veils::veils;

/// L'image arrive un peu plus grande et se pose.
const ZOOM: f32 = 0.06;
/// Une image qui ne vient pas n'est plus attendue : la scène garde la sienne.
const PATIENCE: Duration = Duration::from_secs(12);

/// Les images dont on retient la clarté : la bande d'une fenêtre ordinaire, et de quoi revenir.
const KEPT: usize = 12;

pub struct Decor {
    /// La taille de la scène : celle où l'image se décode.
    size: Size<Pixels>,
    /// Où commencent les mots : le voile de lecture s'y cale.
    words: Pixels,
    /// Ce qu'on sait de la clarté des dernières images.
    lights: Vec<(String, Lights)>,
    /// Du dessous au dessus : l'image pleine, et celle qui fond par-dessus.
    shots: Vec<Shot>,
    /// L'image voulue, pas encore décodée.
    wanted: Option<(String, Instant)>,
    /// Un clic l'a demandée : elle paraîtra sans bouger.
    chosen: bool,
    ticker: Option<Task<()>>,
    /// Où elle se montre.
    window: Option<AnyWindowHandle>,
    /// La scène est loin de l'écran : l'horloge tourne, rien ne se redessine.
    away: bool,
}

/// La clé sous laquelle une image se resserre.
fn key(decor: EntityId, url: &str) -> u64 {
    mover::key(("scene.decor", decor, url))
}

/// Où en est son lent mouvement ; `None` : à sa place.
fn closing(shot: &Shot) -> Option<SceneMove> {
    let travel = shot.travel();
    (travel < 1.0).then(|| SceneMove {
        scale: 1.0 + ZOOM * (1.0 - theme::ease_out()(travel)),
        ..SceneMove::default()
    })
}

impl Decor {
    pub fn new(_: &mut Context<Self>) -> Self {
        Self {
            size: Size::default(),
            words: Pixels::ZERO,
            lights: Vec::new(),
            shots: Vec::new(),
            wanted: None,
            chosen: false,
            ticker: None,
            window: None,
            away: false,
        }
    }

    /// La scène est-elle loin de l'écran ?
    pub fn set_away(&mut self, away: bool) {
        self.away = away;
    }

    /// Celle qu'elle montre, ou attend.
    fn current(&self) -> Option<&String> {
        let wanted = self.wanted.as_ref().map(|(url, _)| url);
        wanted.or(self.shots.last().and_then(|shot| shot.url.as_ref()))
    }

    /// Cette image sera peut-être choisie : elle se décode, à la taille de la scène.
    pub fn expect(&self, url: &str, scale: f32, cx: &mut Context<Self>) {
        images::warm_at(url, self.size, scale, cx);
    }

    /// Montre cette image (rien si c'est déjà la sienne) ; `aspect` : sa largeur sur sa hauteur ; `chosen` : un
    /// clic l'a demandée, elle ne bouge pas.
    pub fn show(&mut self, url: &str, aspect: f32, chosen: bool, cx: &mut Context<Self>) {
        if self.current().is_some_and(|current| current == url) {
            return;
        }
        self.chosen = chosen;
        // Revenir à l'image encore à l'écran : elle ne s'attend pas.
        self.wanted = Some((url.to_owned(), Instant::now()));
        self.light(url, aspect, cx);
        self.wake(cx);
        cx.notify();
    }

    /// Un titre sans image : le décor du précédent s'efface, il n'est pas le sien.
    pub fn show_nothing(&mut self, cx: &mut Context<Self>) {
        self.wanted = None;
        if self.shots.last().is_some_and(|shot| shot.url.is_some()) {
            self.shots.push(Shot {
                url: None,
                since: Instant::now(),
                entry: false,
                still: true,
            });
            self.wake(cx);
            cx.notify();
        }
    }

    pub fn place(&mut self, size: Size<Pixels>, words: Pixels, cx: &mut Context<Self>) {
        if (self.size, self.words) != (size, words) {
            (self.size, self.words) = (size, words);
            cx.notify();
        }
    }

    fn wake(&mut self, cx: &mut Context<Self>) {
        if self.ticker.is_some() {
            return;
        }
        self.ticker = Some(cx.spawn(async move |decor, cx| {
            loop {
                cx.background_executor().timer(TICK).await;
                let told = decor.update(cx, |decor, cx| {
                    let more = decor.busy();
                    let glide = decor.glides(cx.entity_id());
                    if glide.is_none() || !more {
                        cx.notify();
                    }
                    if !more {
                        decor.ticker = None;
                    }
                    (more, glide.filter(|_| more && !decor.away))
                });
                let Ok((true, glide)) = told else { break };
                if let Some((window, key, at)) = glide {
                    let _ = window.update(cx, |_, window, _| {
                        window.set_scene_move(key, Some(at));
                        window.redraw_scene();
                    });
                }
            }
        }));
    }

    /// Il ne reste que le lent mouvement de l'image pleine : où elle en est.
    fn glides(&self, me: EntityId) -> Option<(AnyWindowHandle, u64, SceneMove)> {
        let shot = self
            .shots
            .last()
            .filter(|shot| shot.settled() && self.wanted.is_none())?;
        Some((self.window?, key(me, shot.url.as_ref()?), closing(shot)?))
    }

    /// Y a-t-il encore quelque chose à attendre ou à mener ?
    fn busy(&self) -> bool {
        self.wanted.is_some()
            || self
                .shots
                .last()
                .is_some_and(|shot| !shot.settled() || shot.travel() < 1.0)
    }

    /// L'image attendue est-elle là ? Elle prend la scène ; une image qui a échoué, ou trop longue, la laisse.
    fn settle(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some((url, since)) = &self.wanted {
            match images::decoded(url, self.size, false, window, cx) {
                Some(true) => {
                    let entry = self.shots.is_empty();
                    let url = url.clone();
                    self.wanted = None;
                    self.shots.push(Shot {
                        url: Some(url),
                        since: Instant::now(),
                        entry,
                        still: self.chosen,
                    });
                }
                Some(false) => self.wanted = None,
                None if since.elapsed() > PATIENCE => self.wanted = None,
                None => {}
            }
        }
        // Une image pleine cache tout ce qui est dessous.
        if let Some(full) = self.shots.iter().rposition(Shot::settled) {
            for url in self.shots.drain(..full).filter_map(|shot| shot.url) {
                window.set_scene_move(key(cx.entity_id(), &url), None);
            }
        }
    }

    fn layers(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        self.window = Some(window.window_handle());
        self.settle(window, cx);
        let (size, page) = (self.size, theme::palette().surface_0);
        if self.shots.iter().any(|shot| !shot.settled()) {
            window.request_animation_frame();
        }
        let layer = |url: &str, opacity: f32| {
            div().absolute().inset_0().child(
                ImageBox::new(SharedString::from(format!("scene-{url}")), Some(url.to_owned()))
                    .display_size(size)
                    .placeholder(Placeholder::None)
                    .eager()
                    .group_opacity(opacity),
            )
        };
        let me = cx.entity_id();
        let mut layers: Vec<AnyElement> = self
            .shots
            .iter()
            .map(|shot| match &shot.url {
                Some(url) => {
                    window.set_scene_move(key(me, url), closing(shot));
                    mover(key(me, url), layer(url, shot.opacity())).into_any_element()
                }
                None => div()
                    .absolute()
                    .inset_0()
                    .bg(page)
                    .opacity(shot.opacity())
                    .into_any_element(),
            })
            .collect();
        // Attendue, elle se charge sans se voir : `0.001`, une opacité nulle ne la demanderait pas.
        if let Some((url, _)) = &self.wanted {
            layers.push(layer(url, 0.001).into_any_element());
        }
        layers
    }
}

impl Decor {
    /// Relit cette image en petit : où elle est claire (`glow`). Une fois.
    fn light(&mut self, url: &str, aspect: f32, cx: &mut Context<Self>) {
        if self.lights.iter().any(|(known, _)| known == url) {
            return;
        }
        let (url, pixels) = (url.to_owned(), images::pixels(url, SIDE, cx));
        cx.spawn(async move |decor, cx| {
            let Some(rgba) = pixels.await else { return };
            let _ = decor.update(cx, |decor, cx| {
                decor.lights.push((url, Lights::of(rgba, aspect)));
                if decor.lights.len() > KEPT {
                    decor.lights.remove(0);
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Ce qu'on sait de la clarté de l'image montrée ; rien tant qu'elle n'est pas relue.
    pub fn lights(&self) -> Option<&Lights> {
        let shown = self.shots.last()?.url.as_ref()?;
        self.lights
            .iter()
            .find(|(url, _)| url == shown)
            .map(|(_, lights)| lights)
    }
}

impl Render for Decor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let layers = self.layers(window, cx);
        div()
            .relative()
            .size_full()
            // La scène garde ses bords : l'image traîne derrière elle au défilement.
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .overflow_hidden()
                    .child(depth::far(div().absolute().inset_0().children(layers), cx)),
            )
            .child(veils(self.words).absolute().inset_0().size_full())
    }
}
