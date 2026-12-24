//! LE SPECTRE d'une bibliothèque rangée par couleur (`.spec`) : chaque titre y a son trait, dans l'ordre de la
//! grille. Le pointeur l'élargit et dit son nom ; un clic ouvre sa fiche. Tant que des affiches restent à
//! lire, il se remplit de gauche à droite. Un autre tri : il se referme.
//!
//! Il se peint d'un seul geste (des aplats de deux ou trois points) : mille titres ne coûtent pas plus que vingt.
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    App, Bounds, Context, Entity, EventEmitter, IntoElement, Pixels, Render, Task, Window, canvas, div, prelude::*, px,
};
use tentacle_gpui_kit::cards::{TitleCard, card_title};
use tentacle_gpui_kit::motion::Tween;
use tentacle_gpui_kit::motion::mover::{self, Go, Pose, mover};
use tentacle_gpui_kit::motion::spring::{SLIDE, slowed};
use tentacle_gpui_kit::theme::extract::Tone;
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{arrival, bench, route, t};

use super::bands::{Band, RADIUS, edges, paint};

const HEIGHT: f32 = 86.0;
/// Ses marges : sous la rangée des tris, au-dessus de la grille ; refermé, il n'en reste que la seconde.
const ABOVE: f32 = 22.0;
const BELOW: f32 = 28.0;
const BELOW_CLOSED: f32 = 24.0;
/// En dessous, pas de spectre.
const FEWEST: usize = 5;
const GROW: Duration = Duration::from_millis(350);
/// Refermé, il se fond en ce temps ; la grille remonte déjà.
const FADES: Duration = Duration::from_millis(300);

/// Le titre visé dans le spectre (`None` : le pointeur l'a quitté).
pub(super) struct SpectrumOver(pub Option<String>);

pub(super) struct Spectrum {
    bands: Rc<Vec<Band>>,
    /// Les titres de la bibliothèque, lus ou non.
    total: usize,
    /// Il a sa place ; et ce qu'il en était au dernier rendu (`None` : jamais rendu).
    open: bool,
    was: Option<bool>,
    key: u64,
    /// Refermé, il se dessine encore jusque-là.
    fades: Option<Task<()>>,
    /// Le trait visé, et le précédent qui se resserre.
    over: Option<usize>,
    grown: Vec<(usize, Tween)>,
    bounds: Rc<Cell<Bounds<Pixels>>>,
}

impl EventEmitter<SpectrumOver> for Spectrum {}

impl Spectrum {
    pub fn new(open: bool, cx: &mut Context<Self>) -> Self {
        Self {
            bands: Rc::default(),
            total: 0,
            open,
            was: None,
            key: mover::key(("library.spectrum", cx.entity_id())),
            fades: None,
            over: None,
            grown: Vec::new(),
            bounds: Rc::default(),
        }
    }

    pub fn show(&mut self, bands: Vec<(Tone, Entity<TitleCard>)>, total: usize, cx: &mut Context<Self>) {
        let bands = bands.into_iter().map(|(tone, card)| Band::new(tone, card));
        self.bands = Rc::new(bands.collect());
        self.total = total;
        (self.over, self.grown) = (None, Vec::new());
        // Une poignée de titres n'a pas d'arc-en-ciel à montrer.
        self.open = total >= FEWEST;
        cx.notify();
    }

    pub fn close(&mut self, cx: &mut Context<Self>) {
        self.open = false;
        cx.notify();
    }

    /// Il vient de s'ouvrir (il descend de la barre), ou de se fermer (il se fond) : sa place, elle, change d'un coup,
    /// et la grille glisse (`motion::flow`).
    fn turn(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let was = self.was.replace(self.open);
        if was.is_none_or(|was| was == self.open) {
            return;
        }
        if self.open {
            self.fades = None;
            let from = Pose {
                y: -26.0,
                hidden: [0.0, 0.0, 0.9, 0.0],
                ..Pose::born(1.0)
            };
            mover::leave_from(self.key, from, Go::with(SLIDE), window, cx);
        } else {
            let key = self.key;
            mover::go(key, Pose::born(0.98), Go::with(SLIDE), window, cx);
            self.fades = Some(cx.spawn_in(window, async move |spectrum, cx| {
                cx.background_executor().timer(FADES.mul_f32(slowed())).await;
                let _ = spectrum.update_in(cx, |spectrum, window, cx| {
                    spectrum.fades = None;
                    mover::forget(key, window, cx);
                    cx.notify();
                });
            }));
        }
    }

    fn share(&self) -> f32 {
        f32::from(self.bounds.get().size.width) / self.total.max(1) as f32
    }

    fn wide(&self) -> Vec<(usize, f32)> {
        (self.grown.iter())
            .map(|(at, tween)| (*at, tween.value(theme::ease_out())))
            .collect()
    }

    fn aim(&mut self, x: Pixels, cx: &mut Context<Self>) {
        let local = f32::from(x - self.bounds.get().left());
        let edges = edges(self.bands.len(), self.share(), &self.wide());
        let over = edges.windows(2).position(|pair| (pair[0]..pair[1]).contains(&local));
        self.point_at(over, cx);
    }

    fn point_at(&mut self, over: Option<usize>, cx: &mut Context<Self>) {
        if self.over == over {
            return;
        }
        self.over = over;
        self.grown
            .retain(|(_, tween)| tween.is_running() || tween.target() > 0.0);
        for (at, tween) in &mut self.grown {
            tween.go(if Some(*at) == over { 1.0 } else { 0.0 }, GROW, theme::ease_out());
        }
        if let Some(at) = over.filter(|at| self.grown.iter().all(|(known, _)| known != at)) {
            let mut tween = Tween::at(0.0);
            tween.go(1.0, GROW, theme::ease_out());
            self.grown.push((at, tween));
        }
        let poster = over.and_then(|at| self.bands[at].card.read(cx).model().poster_url.clone());
        cx.emit(SpectrumOver(poster));
        cx.notify();
    }

    fn open_title(&self, cx: &mut Context<Self>) {
        let Some(card) = self.over.map(|at| self.bands[at].card.read(cx).model().clone()) else {
            return;
        };
        arrival::hand_over(cx, &card.item.id, card.clone());
        route::navigate(format!("/media/{}{}", card.item.id, card.detail_query).as_str(), cx);
    }

    /// Le nom du trait visé, au-dessus de lui.
    fn name(&self, cx: &App) -> Option<impl IntoElement + use<>> {
        let at = self.over?;
        let p = theme::palette();
        let edges = edges(self.bands.len(), self.share(), &self.wide());
        let middle = (edges[at] + edges[at + 1]) / 2.0;
        let width = f32::from(self.bounds.get().size.width);
        // Une boîte plus large que le nom, centrée sur le trait, sans sortir du spectre.
        let half = 150.0f32.min(width / 2.0);
        let left = (middle - half).clamp(0.0, (width - half * 2.0).max(0.0));
        let label = div()
            .max_w_full()
            .px(px(12.0))
            .py(px(5.0))
            .rounded(theme::RADIUS_PILL)
            .bg(p.surface_3)
            .shadow(theme::shadow_dropdown())
            .text_size(px(13.0))
            .line_height(px(18.0))
            .font_weight(WEIGHT_SEMIBOLD)
            .text_color(p.text_primary)
            .truncate()
            .child(card_title(self.bands[at].card.read(cx).model()));
        // Calé du côté où le trait se trouve quand la boîte bute sur un bord.
        let place = div().absolute().top(px(-14.0)).left(px(left)).w(px(half * 2.0)).flex();
        let place = if middle < half {
            place.justify_start()
        } else if middle > width - half {
            place.justify_end()
        } else {
            place.justify_center()
        };
        Some(place.child(label))
    }
}

impl Render for Spectrum {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        self.turn(window, cx);
        if self.grown.iter().any(|(_, tween)| tween.is_running()) {
            window.request_animation_frame();
        }
        let holder = div().relative().w_full();
        let holder = if self.open {
            holder.pt(px(ABOVE)).pb(px(BELOW))
        } else {
            holder.pb(px(BELOW_CLOSED))
        };
        if !self.open && self.fades.is_none() {
            return holder.into_any_element();
        }
        let (bands, bounds, total, wide) = (self.bands.clone(), self.bounds.clone(), self.total, self.wide());
        let reading = self.bands.len() < self.total;
        let told = reading.then(|| {
            // Écrit dans ce qui reste à remplir.
            let read = self.bands.len() as f32 / self.total.max(1) as f32;
            (read < 0.6).then(|| {
                div()
                    .absolute()
                    .right(px(18.0))
                    .top_0()
                    .bottom_0()
                    .flex()
                    .items_center()
                    .text_size(px(13.5))
                    .font_weight(WEIGHT_SEMIBOLD)
                    .text_color(p.text_tertiary)
                    .child(t!("mue:library.reading", count = self.total - self.bands.len()))
            })
        });
        let strip = div()
            .id("library.spectrum")
            .children(bench::probe("library.spectrum"))
            .relative()
            .w_full()
            .h(px(HEIGHT))
            .rounded(px(RADIUS))
            .when(reading || total == 0, |strip| strip.bg(p.fill_subtle))
            .when(!self.bands.is_empty(), |strip| strip.cursor_pointer())
            .child(
                canvas(
                    move |frame, _, _| bounds.set(frame),
                    move |frame, (), window, _| {
                        let share = f32::from(frame.size.width) / total.max(1) as f32;
                        paint(&bands, &edges(bands.len(), share, &wide), frame, window);
                    },
                )
                .absolute()
                .inset_0()
                .size_full(),
            )
            .children(told.flatten())
            .on_mouse_move(cx.listener(|spectrum, event: &gpui::MouseMoveEvent, _, cx| {
                spectrum.aim(event.position.x, cx);
            }))
            .on_hover(cx.listener(|spectrum, hovered: &bool, _, cx| {
                if !hovered {
                    spectrum.point_at(None, cx);
                }
            }))
            .on_click(cx.listener(|spectrum, _, _, cx| spectrum.open_title(cx)));
        let strip = mover(self.key, strip);
        if !self.open {
            let left = div().absolute().top(px(ABOVE)).left_0().right_0().child(strip);
            return holder.child(left).into_any_element();
        }
        holder
            .child(div().relative().child(strip).children(self.name(cx)))
            .into_any_element()
    }
}
