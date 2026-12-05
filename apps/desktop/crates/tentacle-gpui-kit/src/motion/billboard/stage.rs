//! Le DÉCOR d'une bannière, sans son contenu — `HeroBillboard` (cadre, `AmbilightLayer`,
//! `HeroBackdrop`, `HeroScrims`) et `RecoHeroBackdrop` de la référence : UNE bannière pour
//! l'accueil et pour « Pour vous » (D-17). Le halo derrière le cadre, le fond et son travelling
//! (1 → 1,06 en 8 s, linéaire, 30 paliers par seconde), le fondu enchaîné d'une image à la
//! suivante (la nouvelle fond PAR-DESSUS l'ancienne, restée pleine dessous, 1,2 s ease-out), la
//! première image en 240 ms (jamais une seconde de noir), les voiles et le filet du cadre.
//!
//! ```ignore
//! let stage = cx.new(HeroStage::new);
//! cx.observe(&stage, |_, _, cx| cx.notify()).detach();
//! stage.update(cx, |stage, cx| stage.show(StageSlide { key, image_url, halo_url }, cx));
//! // Au rendu : la section entière (gouttières, halo, cadre), le contenu posé dans le cadre.
//! let frame = billboard::frame_size(window);
//! billboard::section(stage.read(cx), frame, vec![mon_contenu.into_any_element()], window)
//! ```
//!
//! Le fond ET le halo suivent la même piste (`backdrop.rs`) : ils changent ensemble, quand les
//! images de la diapositive voulue sont décodées. L'horloge ne bat que pendant un travelling ou un
//! fondu ; au repos, rien.
use std::cell::Cell;
use std::time::{Duration, Instant};

use crate::{bench, device, images, rail, theme};
use gpui::{
    AnyElement, AnyWindowHandle, Context, Div, EventEmitter, Pixels, Size, Stateful, Task, Window, div, prelude::*, px,
    size,
};

use super::backdrop::BackdropTrack;
use super::layers;
use super::timing::{self as motion, ROTATE, TICK};

/// Ce qu'une bannière montre : la clé de la diapositive (le fondu enchaîné part à son
/// changement), l'adresse de son fond et celle de la source de son halo (déjà faites).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StageSlide {
    pub key: String,
    pub image_url: Option<String>,
    pub halo_url: Option<String>,
}

/// Le travelling de la diapositive montrée est allé au bout (la rotation de l'accueil s'y cale).
pub struct TravelEnded;

pub struct HeroStage {
    current: Option<StageSlide>,
    started: Instant,
    /// La diapositive suivante, chargée d'avance (invisible) pendant la seconde moitié du
    /// travelling : le fondu enchaîné ne part jamais vers une image absente (`useLoadedSlide`).
    next: Option<StageSlide>,
    ticker: Option<Task<()>>,
    /// Le DÉCOR montré (fond et halo) attend que les images voulues soient décodées (`backdrop.rs`).
    backdrop: BackdropTrack,
    /// La fenêtre et le cadre du dernier dessin : l'horloge demande par eux si les images attendues
    /// sont décodées (`images::decoded`).
    seen: Cell<Option<(AnyWindowHandle, Size<Pixels>)>>,
}

impl EventEmitter<TravelEnded> for HeroStage {}

/// Le cadre d'une bannière dans cette fenêtre : la page moins ses gouttières, 76 % de la hauteur.
pub fn frame_size(window: &Window) -> Size<Pixels> {
    size(
        rail::page_width(window) - theme::ROW_GUTTER_DESKTOP * 2.0,
        motion::frame_height(Some(window.viewport_size().height)),
    )
}

impl HeroStage {
    pub fn new(_: &mut Context<Self>) -> Self {
        Self {
            current: None,
            started: Instant::now(),
            next: None,
            ticker: None,
            backdrop: BackdropTrack::default(),
            seen: Cell::new(None),
        }
    }

    /// La diapositive qui suivra (l'accueil la donne ; « Pour vous » n'en a pas).
    pub fn preload(&mut self, next: Option<StageSlide>) {
        self.next = next;
    }

    /// Depuis quand la diapositive montrée est là (le fondu du texte de la bannière s'y cale).
    pub fn since(&self) -> Duration {
        self.started.elapsed()
    }

    /// Montre cette diapositive : même clé, ses adresses seulement ; une autre, le fondu enchaîné.
    pub fn show(&mut self, slide: StageSlide, cx: &mut Context<Self>) {
        self.backdrop.want(slide.clone());
        if let Some(current) = self.current.as_mut()
            && current.key == slide.key
        {
            if *current != slide {
                *current = slide;
                cx.notify();
            }
            return;
        }
        self.current = Some(slide);
        self.started = Instant::now();
        // La minuterie d'une diapositive immobile (animations réduites) cède à l'horloge du fondu.
        self.ticker = None;
        self.wake(cx);
        cx.notify();
    }

    /// L'avancée du travelling de la diapositive montrée (0 → 1 en 8 s).
    pub fn travel(&self) -> f32 {
        (self.started.elapsed().as_secs_f32() / ROTATE.as_secs_f32()).clamp(0.0, 1.0)
    }

    /// L'horloge : 30 images par seconde tant que le travelling ou le fondu court.
    fn wake(&mut self, cx: &mut Context<Self>) {
        if self.ticker.is_some() {
            return;
        }
        self.ticker = Some(cx.spawn(async move |stage, cx| {
            loop {
                cx.background_executor().timer(TICK).await;
                let alive = stage.update(cx, |stage, cx| stage.tick(cx));
                if !matches!(alive, Ok(true)) {
                    break;
                }
            }
        }));
    }

    fn tick(&mut self, cx: &mut Context<Self>) -> bool {
        // Les images de la diapositive voulue (fond, halo) sont-elles décodées ?
        let (image, halo) = match (self.backdrop.awaited().cloned(), self.seen.get()) {
            (Some(wanted), Some((window, frame))) => window
                .update(cx, |_, window, cx| {
                    let image = wanted
                        .image_url
                        .as_deref()
                        .and_then(|url| images::decoded(url, frame, false, window, cx));
                    let halo = wanted
                        .halo_url
                        .as_deref()
                        .and_then(|url| layers::halo_decoded(url, frame, window, cx));
                    (image, halo)
                })
                .unwrap_or_default(),
            _ => (None, None),
        };
        let backdrop_busy = self.backdrop.settle(image, halo);
        if self.travel() >= 1.0 && !backdrop_busy {
            self.ticker = None;
            cx.notify();
            cx.emit(TravelEnded);
            return false;
        }
        // Animations réduites ou économie d'énergie (M-8) : l'image est immobile (`Placed::travel`) —
        // l'horloge ne bat plus, une seule minuterie dit la fin de la diapositive à son heure.
        if device::reduced_motion() && !backdrop_busy {
            let remaining = ROTATE.saturating_sub(self.started.elapsed());
            cx.notify();
            self.ticker = Some(cx.spawn(async move |stage, cx| {
                cx.background_executor().timer(remaining).await;
                let _ = stage.update(cx, |stage, cx| {
                    stage.ticker = None;
                    cx.emit(TravelEnded);
                });
            }));
            return false;
        }
        cx.notify();
        true
    }

    /// Le halo derrière le cadre : au pas du fond (`BackdropTrack::halos`), et celui de la suivante
    /// chargé d'avance, invisible, comme son fond.
    fn halo(&self, frame: Size<Pixels>) -> Vec<Div> {
        let mut halos = self.backdrop.halos(frame);
        if let Some(next) = self.preloaded() {
            halos.push(layers::halo(&next.key, next.halo_url.clone(), frame, 0.0, 0.001));
        }
        halos
    }

    /// La suivante, à charger d'avance (invisible) pendant la seconde moitié du travelling.
    fn preloaded(&self) -> Option<&StageSlide> {
        self.next
            .as_ref()
            .filter(|next| self.travel() > 0.5 && self.current.as_ref().is_none_or(|current| current.key != next.key))
    }

    /// Le cadre : les fonds en fondu enchaîné, les voiles, le contenu, le filet.
    fn frame(&self, frame: Size<Pixels>, content: Vec<AnyElement>, window: &mut Window) -> Stateful<Div> {
        // Le fondu se joue à la cadence de l'écran (la référence : sur le compositeur) ; le
        // travelling, lui, à 30 paliers par seconde (l'horloge).
        if self.backdrop.animating() {
            window.request_animation_frame();
        }
        let mut layers = div()
            .id("hero-frame")
            .relative()
            .children(bench::probe("hero.frame"))
            .w(frame.width)
            .h(frame.height)
            .rounded(layers::FRAME_RADIUS)
            .bg(theme::palette().surface_2);
        self.seen.set(Some((window.window_handle(), frame)));
        layers = layers.children(self.backdrop.layers(frame));
        // Chargée d'avance, invisible : `0.001` et non 0 (une opacité nulle ne peint rien).
        if let Some(next) = self.preloaded() {
            layers = layers.child(layers::backdrop(&next.key, next.image_url.clone(), frame, 0.0, 0.001));
        }
        layers
            .children(layers::scrims())
            .children(content)
            .child(layers::frame_edge())
    }
}

/// La section entière d'une bannière : les gouttières des rangées, le halo, le cadre et son contenu.
pub fn section(stage: &HeroStage, frame: Size<Pixels>, content: Vec<AnyElement>, window: &mut Window) -> Div {
    div()
        .relative()
        .w_full()
        .px(theme::ROW_GUTTER_DESKTOP)
        .pb(px(40.0))
        .child(
            div()
                .relative()
                // L'intensité du halo sur leur CONTENEUR, comme `AmbilightLayer`. GPUI l'applique à
                // CHAQUE halo (pas d'opacité de groupe) : les halos du dessous compensent
                // (`group_opacities`).
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .opacity(layers::halo_opacity())
                        .children(stage.halo(frame)),
                )
                .child(stage.frame(frame, content, window)),
        )
}
