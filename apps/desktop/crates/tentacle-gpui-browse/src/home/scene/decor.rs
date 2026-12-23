//! LE DÉCOR de la scène : le grand décor du titre montré, d'un bord à l'autre de la fenêtre et sous la
//! colonne. Un titre choisi : son image attend d'être décodée, puis fond par-dessus la précédente,
//! restée pleine (700 ms) ; elle se resserre lentement (1,06 → 1 en 8 s). L'horloge ne bat que pendant
//! une attente, un fondu ou ce mouvement ; au repos, rien.
use std::time::{Duration, Instant};

use gpui::{App, Context, Div, Pixels, SharedString, Size, Task, Window, div, prelude::*};
use tentacle_gpui_kit::cards::Tween;
use tentacle_gpui_kit::images::{self, ImageBox, Placeholder};
use tentacle_gpui_kit::motion::billboard::timing::{ENTRY_FADE, ROTATE, TICK, fade};
use tentacle_gpui_kit::{device, theme};

use super::shade::{Inks, Lights, SIDE, Words, needed, shade};
use super::veils::{edge, veils};

/// Le fondu d'un décor à l'autre : le temps du passage des couleurs.
const CROSSFADE: Duration = Duration::from_millis(700);
/// L'image arrive un peu plus grande et se pose.
const ZOOM: f32 = 0.06;
/// Une image qui ne vient pas n'est plus attendue : la scène garde la sienne.
const PATIENCE: Duration = Duration::from_secs(12);

/// Les images dont on retient la clarté : la bande d'une fenêtre ordinaire, et de quoi revenir.
const KEPT: usize = 12;

struct Shot {
    url: String,
    since: Instant,
    /// La toute première image : un fondu court, jamais une seconde de fond nu.
    entry: bool,
}

impl Shot {
    fn length(&self) -> Duration {
        if self.entry { ENTRY_FADE } else { CROSSFADE }
    }

    fn opacity(&self) -> f32 {
        fade(self.since.elapsed(), self.length())
    }

    fn settled(&self) -> bool {
        self.since.elapsed() >= self.length()
    }

    /// L'avancée de son lent mouvement ; immobile quand le mouvement est réduit.
    fn travel(&self) -> f32 {
        if device::reduced_motion() || device::power_saving() {
            return 1.0;
        }
        (self.since.elapsed().as_secs_f32() / ROTATE.as_secs_f32()).clamp(0.0, 1.0)
    }
}

pub struct Decor {
    /// La taille de la scène : celle où l'image se décode.
    size: Size<Pixels>,
    /// Où l'on écrit : le voile et l'ombre s'y calent.
    words: Words,
    /// Ce qu'on sait de la clarté des dernières images.
    lights: Vec<(String, Lights)>,
    /// L'ombre sous le titre et sous le bloc de lecture : elle va vers ce que l'image demande, avec le fondu.
    shades: [Tween; 2],
    /// Du dessous au dessus : l'image pleine, et celle qui fond par-dessus.
    shots: Vec<Shot>,
    /// L'image voulue, pas encore décodée.
    wanted: Option<(String, Instant)>,
    ticker: Option<Task<()>>,
}

impl Decor {
    pub fn new(_: &mut Context<Self>) -> Self {
        Self {
            size: Size::default(),
            words: Words::default(),
            lights: Vec::new(),
            shades: [Tween::at(0.0); 2],
            shots: Vec::new(),
            wanted: None,
            ticker: None,
        }
    }

    /// Montre cette image (rien si c'est déjà la sienne) ; `aspect` : sa largeur sur sa hauteur.
    pub fn show(&mut self, url: &str, aspect: f32, cx: &mut Context<Self>) {
        let current = self
            .wanted
            .as_ref()
            .map(|(url, _)| url)
            .or(self.shots.last().map(|shot| &shot.url));
        if current.is_some_and(|current| current == url) {
            return;
        }
        // Revenir à l'image encore à l'écran : elle ne s'attend pas.
        self.wanted = Some((url.to_owned(), Instant::now()));
        self.light(url, aspect, cx);
        self.wake(cx);
        cx.notify();
    }

    pub fn place(&mut self, size: Size<Pixels>, words: Words, cx: &mut Context<Self>) {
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
                let more = decor.update(cx, |decor, cx| {
                    cx.notify();
                    let more = decor.busy();
                    if !more {
                        decor.ticker = None;
                    }
                    more
                });
                if !matches!(more, Ok(true)) {
                    break;
                }
            }
        }));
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
    fn settle(&mut self, window: &Window, cx: &App) {
        if let Some((url, since)) = &self.wanted {
            match images::decoded(url, self.size, false, window, cx) {
                Some(true) => {
                    let entry = self.shots.is_empty();
                    let url = url.clone();
                    self.wanted = None;
                    self.shots.push(Shot {
                        url,
                        since: Instant::now(),
                        entry,
                    });
                }
                Some(false) => self.wanted = None,
                None if since.elapsed() > PATIENCE => self.wanted = None,
                None => {}
            }
        }
        // Une image pleine cache tout ce qui est dessous.
        if let Some(full) = self.shots.iter().rposition(Shot::settled) {
            self.shots.drain(..full);
        }
    }

    fn layers(&mut self, window: &mut Window, cx: &App) -> Vec<Div> {
        self.settle(window, cx);
        let size = self.size;
        if self.shots.iter().any(|shot| !shot.settled()) {
            window.request_animation_frame();
        }
        let layer = |url: &str, zoom: f32, opacity: f32| {
            div().absolute().inset_0().child(
                ImageBox::new(SharedString::from(format!("scene-{url}")), Some(url.to_owned()))
                    .display_size(size)
                    .placeholder(Placeholder::None)
                    .eager()
                    .group_opacity(opacity)
                    .zoom(zoom),
            )
        };
        let mut layers: Vec<Div> = self
            .shots
            .iter()
            .map(|shot| {
                let settled = theme::ease_out()(shot.travel());
                layer(&shot.url, 1.0 + ZOOM * (1.0 - settled), shot.opacity())
            })
            .collect();
        // Attendue, elle se charge sans se voir : `0.001`, une opacité nulle ne la demanderait pas.
        if let Some((url, _)) = &self.wanted {
            layers.push(layer(url, 1.0, 0.001));
        }
        layers
    }
}

impl Decor {
    /// Relit cette image en petit : où elle est claire (`shade`). Une fois ; elle peut n'arriver qu'après elle.
    fn light(&mut self, url: &str, aspect: f32, cx: &mut Context<Self>) {
        if self.lights.iter().any(|(known, _)| known == url) {
            return;
        }
        let (url, pixels) = (url.to_owned(), images::pixels(url, SIDE, cx));
        cx.spawn(async move |decor, cx| {
            let Some(rgba) = pixels.await else { return };
            let _ = decor.update(cx, |decor, cx| {
                decor.lights.push((url, Lights::of(&rgba, aspect)));
                if decor.lights.len() > KEPT {
                    decor.lights.remove(0);
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// L'ombre que demande l'image du dessus, sous le titre et sous le bloc de lecture ; tant qu'on ne la
    /// connaît pas, rien ne bouge.
    fn darken(&mut self, window: &mut Window) -> Vec<Div> {
        let p = theme::palette();
        let Some(shot) = self.shots.last() else {
            return Vec::new();
        };
        if let Some((_, lights)) = self.lights.iter().find(|(url, _)| *url == shot.url) {
            let inks = Inks {
                page: p.surface_0,
                edge: edge(p.surface_0),
                title: p.text_primary,
                text: [p.text_secondary, p.accent],
            };
            let targets = needed(lights, self.size, self.words, inks);
            for (shade, target) in self.shades.iter_mut().zip(targets) {
                shade.go(target, CROSSFADE, theme::ease_out());
            }
        }
        if self.shades.iter().any(Tween::is_running) {
            window.request_animation_frame();
        }
        [self.words.title, self.words.reading]
            .into_iter()
            .zip(&self.shades)
            .filter_map(|(block, a)| shade(block, p.surface_0, a.value(theme::ease_out())))
            .collect()
    }
}

impl Render for Decor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .relative()
            .size_full()
            .children(self.layers(window, cx))
            .children(self.darken(window))
            .child(veils(self.words.reading.left()).absolute().inset_0().size_full())
    }
}
