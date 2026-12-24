//! LE DÉCOR de la scène : le grand décor du titre montré, d'un bord à l'autre de la fenêtre et sous la
//! colonne. Un titre choisi : son image attend d'être décodée, puis fond par-dessus la précédente,
//! restée pleine (700 ms) ; elle se resserre lentement (1,06 → 1 en 8 s). L'horloge ne bat que pendant
//! une attente, un fondu ou ce mouvement ; au repos, rien.
use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{Bounds, Context, Div, Pixels, SharedString, Size, Task, Window, canvas, div, prelude::*};
use tentacle_gpui_kit::images::{self, ImageBox, Placeholder};
use tentacle_gpui_kit::motion::billboard::timing::{ENTRY_FADE, ROTATE, TICK, fade};
use tentacle_gpui_kit::motion::depth;
use tentacle_gpui_kit::motion::mover::{self, Go, mover};
use tentacle_gpui_kit::motion::spring::{VOYAGE, slowed};
use tentacle_gpui_kit::{device, theme};

use super::glow::{Lights, SIDE};
use super::grow::out_of;
use super::veils::veils;

/// Le fondu d'un décor à l'autre : le temps du passage des couleurs.
const CROSSFADE: Duration = Duration::from_millis(700);
/// Le temps qu'une image sortie de sa vignette met à remplir la scène.
const GROWS: Duration = Duration::from_millis(620);
/// L'image arrive un peu plus grande et se pose.
const ZOOM: f32 = 0.06;
/// Une image qui ne vient pas n'est plus attendue : la scène garde la sienne.
const PATIENCE: Duration = Duration::from_secs(12);

/// Les images dont on retient la clarté : la bande d'une fenêtre ordinaire, et de quoi revenir.
const KEPT: usize = 12;

struct Shot {
    /// `None` : un titre sans image, la couleur de la page.
    url: Option<String>,
    since: Instant,
    /// La toute première image : un fondu court, jamais une seconde de fond nu.
    entry: bool,
    /// Elle sort d'une vignette (`show_from`) et grandit par-dessus la précédente : entière d'emblée.
    grows: Option<u64>,
}

impl Shot {
    fn length(&self) -> Duration {
        match (self.entry, self.grows) {
            (true, _) => ENTRY_FADE,
            (_, Some(_)) => GROWS.mul_f32(slowed()),
            _ => CROSSFADE,
        }
    }

    fn opacity(&self) -> f32 {
        if self.grows.is_some() {
            return 1.0;
        }
        fade(self.since.elapsed(), self.length())
    }

    fn settled(&self) -> bool {
        self.since.elapsed() >= self.length()
    }

    /// L'avancée de son lent mouvement ; immobile quand le mouvement est réduit.
    fn travel(&self) -> f32 {
        if self.url.is_none() || device::reduced_motion() || device::power_saving() {
            return 1.0;
        }
        (self.since.elapsed().as_secs_f32() / ROTATE.as_secs_f32()).clamp(0.0, 1.0)
    }
}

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
    /// La vignette d'où elle sortira ; et la place de la scène, dans la fenêtre.
    from: Option<Bounds<Pixels>>,
    here: Rc<Cell<Bounds<Pixels>>>,
    ticker: Option<Task<()>>,
}

impl Decor {
    pub fn new(_: &mut Context<Self>) -> Self {
        Self {
            size: Size::default(),
            words: Pixels::ZERO,
            lights: Vec::new(),
            shots: Vec::new(),
            wanted: None,
            from: None,
            here: Rc::default(),
            ticker: None,
        }
    }

    /// Montre cette image (rien si c'est déjà la sienne) ; `aspect` : sa largeur sur sa hauteur.
    pub fn show(&mut self, url: &str, aspect: f32, cx: &mut Context<Self>) {
        let current = self
            .wanted
            .as_ref()
            .map(|(url, _)| url)
            .or(self.shots.last().and_then(|shot| shot.url.as_ref()));
        if current.is_some_and(|current| current == url) {
            return;
        }
        // Revenir à l'image encore à l'écran : elle ne s'attend pas.
        self.wanted = Some((url.to_owned(), Instant::now()));
        self.light(url, aspect, cx);
        self.wake(cx);
        cx.notify();
    }

    /// Cette image sera peut-être choisie : elle se décode, à la taille de la scène.
    pub fn expect(&self, url: &str, scale: f32, cx: &mut Context<Self>) {
        images::warm_at(url, self.size, scale, cx);
    }

    /// De même, et elle sort de cette vignette (sa place dans la fenêtre) : elle grandit jusqu'à être la scène.
    pub fn show_from(&mut self, url: &str, aspect: f32, from: Option<Bounds<Pixels>>, cx: &mut Context<Self>) {
        if self.wanted.as_ref().is_none_or(|(wanted, _)| wanted != url) {
            self.from = from;
        }
        self.show(url, aspect, cx);
    }

    /// Un titre sans image : le décor du précédent s'efface, il n'est pas le sien.
    pub fn show_nothing(&mut self, cx: &mut Context<Self>) {
        self.wanted = None;
        if self.shots.last().is_some_and(|shot| shot.url.is_some()) {
            self.shots.push(Shot {
                url: None,
                since: Instant::now(),
                entry: false,
                grows: None,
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
    fn settle(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some((url, since)) = &self.wanted {
            match images::decoded(url, self.size, false, window, cx) {
                Some(true) => {
                    let entry = self.shots.is_empty();
                    let url = url.clone();
                    self.wanted = None;
                    let grows = self.from.take().filter(|_| !entry).and_then(|from| {
                        let key = mover::key(("decor", cx.entity_id(), &url));
                        let pose = out_of(from, self.here.get())?;
                        mover::leave_from(key, pose, Go::with(VOYAGE), window, cx);
                        (!cx.reduce_motion()).then_some(key)
                    });
                    self.shots.push(Shot {
                        url: Some(url),
                        since: Instant::now(),
                        entry,
                        grows,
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

    fn layers(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Vec<Div> {
        self.settle(window, cx);
        let (size, page) = (self.size, theme::palette().surface_0);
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
                match &shot.url {
                    Some(url) => {
                        let image = layer(url, 1.0 + ZOOM * (1.0 - settled), shot.opacity());
                        match shot.grows {
                            Some(key) => div().absolute().inset_0().child(mover(key, image)),
                            None => image,
                        }
                    }
                    None => div().absolute().inset_0().bg(page).opacity(shot.opacity()),
                }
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
        let (here, layers) = (self.here.clone(), self.layers(window, cx));
        let probe = canvas(move |bounds, _, _| here.set(bounds), |_, _, _, _| {});
        div()
            .relative()
            .size_full()
            .child(probe.absolute().inset_0())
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
