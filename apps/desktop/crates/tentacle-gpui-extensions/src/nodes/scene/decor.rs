//! LE DÉCOR d'une scène : la grande image du titre montré, d'un bord à l'autre et sous la colonne. Une autre est
//! choisie : elle attend d'être décodée, puis fond par-dessus la précédente, restée pleine, le temps du passage des
//! couleurs. L'horloge ne bat que pendant une attente ou un fondu ; au repos, rien.
use std::time::{Duration, Instant};

use gpui::{App, Context, Div, Pixels, Render, SharedString, Size, Task, Window, div, prelude::*};
use tentacle_gpui_kit::images::{self, ImageBox, Placeholder};
use tentacle_gpui_kit::motion::billboard::timing::{ENTRY_FADE, TICK, fade};
use tentacle_gpui_kit::paint::scene_veil::{self, TextHeight};

/// Le fondu d'un décor à l'autre : le temps du passage des couleurs.
const CROSSFADE: Duration = Duration::from_millis(700);
/// Une image qui ne vient pas n'est plus attendue : la scène garde la sienne.
const PATIENCE: Duration = Duration::from_secs(12);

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

    fn settled(&self) -> bool {
        self.since.elapsed() >= self.length()
    }
}

pub struct Decor {
    size: Size<Pixels>,
    /// La hauteur des mots : le voile du bas monte avec eux.
    text: TextHeight,
    /// Du dessous au dessus : l'image pleine, et celle qui fond par-dessus.
    shots: Vec<Shot>,
    /// L'image voulue, pas encore décodée.
    wanted: Option<(String, Instant)>,
    ticker: Option<Task<()>>,
}

impl Decor {
    pub fn new(text: TextHeight) -> Self {
        Self {
            size: Size::default(),
            text,
            shots: Vec::new(),
            wanted: None,
            ticker: None,
        }
    }

    pub fn text(&self) -> TextHeight {
        self.text.clone()
    }

    /// Montre cette image à cette taille (rien si c'est déjà la sienne).
    pub fn show(&mut self, url: Option<&str>, size: Size<Pixels>, cx: &mut Context<Self>) {
        if self.size != size {
            self.size = size;
            cx.notify();
        }
        let Some(url) = url else {
            if !self.shots.is_empty() || self.wanted.is_some() {
                self.shots.clear();
                self.wanted = None;
                cx.notify();
            }
            return;
        };
        let last = self.shots.last().map(|shot| &shot.url);
        let current = self.wanted.as_ref().map(|(url, _)| url).or(last);
        if current.is_some_and(|current| current == url) {
            return;
        }
        self.wanted = Some((url.to_owned(), Instant::now()));
        self.wake(cx);
        cx.notify();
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
                    let more = decor.wanted.is_some() || decor.shots.last().is_some_and(|shot| !shot.settled());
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

    /// L'image attendue est-elle là ? Elle prend la scène ; une image qui a échoué, ou trop longue, la laisse.
    fn settle(&mut self, window: &Window, cx: &App) {
        if let Some((url, since)) = &self.wanted {
            match images::decoded(url, self.size, false, window, cx) {
                Some(true) => {
                    let (entry, url) = (self.shots.is_empty(), url.clone());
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
}

impl Render for Decor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.settle(window, cx);
        if self.shots.iter().any(|shot| !shot.settled()) {
            window.request_animation_frame();
        }
        let size = self.size;
        let layer = |url: &str, opacity: f32| -> Div {
            div().absolute().inset_0().child(
                ImageBox::new(SharedString::from(format!("ext-scene-{url}")), Some(url.to_owned()))
                    .display_size(size)
                    .placeholder(Placeholder::None)
                    .eager()
                    .group_opacity(opacity),
            )
        };
        let mut layers: Vec<Div> = self
            .shots
            .iter()
            .map(|shot| layer(&shot.url, fade(shot.since.elapsed(), shot.length())))
            .collect();
        // Attendue, elle se charge sans se voir : une opacité nulle ne la demanderait pas.
        if let Some((url, _)) = &self.wanted {
            layers.push(layer(url, 0.001));
        }
        div()
            .relative()
            .size_full()
            .children(layers)
            .child(scene_veil::scene(self.text.clone()))
    }
}
