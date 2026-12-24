//! LE SPECTRE d'une bibliothèque rangée par couleur (`.spec`) : chaque titre y a son trait, dans l'ordre de la
//! grille. Le pointeur l'élargit et dit son nom ; un clic ouvre sa fiche. Tant que des affiches restent à
//! lire, il se remplit de gauche à droite. Un autre tri : il se referme.
//!
//! Il se peint d'un seul geste (des aplats de deux ou trois points) : mille titres ne coûtent pas plus que vingt.
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    Bounds, Context, EventEmitter, IntoElement, Pixels, Render, Rgba, Window, canvas, div, fill, point, prelude::*, px,
    size,
};
use tentacle_client::CardModel;
use tentacle_gpui_kit::cards::card_title;
use tentacle_gpui_kit::motion::Tween;
use tentacle_gpui_kit::theme::extract::{TINTS, Tone};
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{arrival, bench, device, route, t};

const HEIGHT: f32 = 86.0;
const RADIUS: f32 = 14.0;
/// Ses marges : sous la rangée des tris, au-dessus de la grille ; refermé, il n'en reste que la seconde.
const ABOVE: f32 = 22.0;
const BELOW: f32 = 28.0;
const BELOW_CLOSED: f32 = 24.0;
/// Le trait visé prend 3,4 parts (`flex-grow: 3.4`) ; dans une grande bibliothèque, assez pour se voir.
const GROWN: f32 = 3.4;
const GROWN_LEAST: f32 = 34.0;
const GROW: Duration = Duration::from_millis(350);
const OPEN: Duration = Duration::from_millis(500);
/// La largeur d'un aplat.
const STRIPE: f32 = 2.5;

/// Le titre visé dans le spectre (`None` : le pointeur l'a quitté).
pub(super) struct SpectrumOver(pub Option<String>);

struct Band {
    tints: [Rgba; TINTS],
    /// Leur moyenne : tout ce qu'il reste d'un titre quand mille se partagent la largeur.
    whole: Rgba,
    card: CardModel,
}

/// Où tombent les traits : le bord gauche de chacun, et la fin du dernier. PUR.
fn edges(count: usize, share: f32, wide: &[(usize, f32)]) -> Vec<f32> {
    // Ce que les traits visés prennent, les autres le rendent à parts égales.
    let grown = |index: usize| {
        let extra = (share * GROWN).max(GROWN_LEAST) - share;
        wide.iter().filter(|(at, _)| *at == index).map(|(_, t)| extra * t).sum::<f32>()
    };
    let whole = share * count as f32;
    let taken: f32 = wide.iter().map(|(at, _)| grown(*at)).sum();
    let scale = whole / (whole + taken).max(1.0);
    let mut x = 0.0;
    let mut out = Vec::with_capacity(count + 1);
    out.push(0.0);
    for index in 0..count {
        x += (share + grown(index)) * scale;
        out.push(x);
    }
    out
}

pub(super) struct Spectrum {
    bands: Rc<Vec<Band>>,
    /// Les titres de la bibliothèque, lus ou non.
    total: usize,
    open: Tween,
    /// Le trait visé, et le précédent qui se resserre.
    over: Option<usize>,
    grown: Vec<(usize, Tween)>,
    bounds: Rc<Cell<Bounds<Pixels>>>,
}

impl EventEmitter<SpectrumOver> for Spectrum {}

impl Spectrum {
    pub fn new(open: bool) -> Self {
        Self {
            bands: Rc::default(),
            total: 0,
            open: Tween::at(if open { 1.0 } else { 0.0 }),
            over: None,
            grown: Vec::new(),
            bounds: Rc::default(),
        }
    }

    pub fn show(&mut self, bands: Vec<(Tone, CardModel)>, total: usize, cx: &mut Context<Self>) {
        let bands = bands.into_iter().map(|(tone, card)| {
            let color = |rgb: [u8; 3]| Rgba {
                r: f32::from(rgb[0]) / 255.0,
                g: f32::from(rgb[1]) / 255.0,
                b: f32::from(rgb[2]) / 255.0,
                a: 1.0,
            };
            let tints = tone.tints.map(color);
            let part = |of: fn(&Rgba) -> f32| tints.iter().map(of).sum::<f32>() / TINTS as f32;
            Band {
                whole: Rgba { r: part(|c| c.r), g: part(|c| c.g), b: part(|c| c.b), a: 1.0 },
                tints,
                card,
            }
        });
        self.bands = Rc::new(bands.collect());
        self.total = total;
        (self.over, self.grown) = (None, Vec::new());
        self.turn(1.0);
        cx.notify();
    }

    pub fn close(&mut self, cx: &mut Context<Self>) {
        self.turn(0.0);
        cx.notify();
    }

    fn turn(&mut self, open: f32) {
        if device::reduced_motion() {
            self.open.snap(open);
        } else {
            self.open.go(open, OPEN, theme::ease_out());
        }
    }

    fn share(&self) -> f32 {
        f32::from(self.bounds.get().size.width) / self.total.max(1) as f32
    }

    fn wide(&self) -> Vec<(usize, f32)> {
        (self.grown.iter()).map(|(at, tween)| (*at, tween.value(theme::ease_out()))).collect()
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
        self.grown.retain(|(_, tween)| tween.is_running() || tween.target() > 0.0);
        for (at, tween) in &mut self.grown {
            tween.go(if Some(*at) == over { 1.0 } else { 0.0 }, GROW, theme::ease_out());
        }
        if let Some(at) = over.filter(|at| self.grown.iter().all(|(known, _)| known != at)) {
            let mut tween = Tween::at(0.0);
            tween.go(1.0, GROW, theme::ease_out());
            self.grown.push((at, tween));
        }
        let poster = over.and_then(|at| self.bands[at].card.poster_url.clone());
        cx.emit(SpectrumOver(poster));
        cx.notify();
    }

    fn open_title(&self, cx: &mut Context<Self>) {
        let Some(card) = self.over.map(|at| &self.bands[at].card) else {
            return;
        };
        arrival::hand_over(cx, &card.item.id, card.clone());
        route::navigate(format!("/media/{}{}", card.item.id, card.detail_query).as_str(), cx);
    }

    /// Le nom du trait visé, au-dessus de lui.
    fn name(&self) -> Option<impl IntoElement + use<>> {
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
            .child(card_title(&self.bands[at].card));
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

/// Peint les traits dans `bounds`, ses coins ronds taillés colonne par colonne (GPUI ne rogne pas à l'arrondi).
fn paint(bands: &[Band], edges: &[f32], bounds: Bounds<Pixels>, window: &mut Window) {
    let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    let radius = RADIUS.min(height / 2.0);
    let inset = |x: f32| {
        let into = radius - x.min(width - x);
        if into <= 0.0 { 0.0 } else { radius - (radius * radius - into * into).max(0.0).sqrt() }
    };
    let mut column = |from: f32, to: f32, color: Rgba| {
        let cut = inset((from + to) / 2.0);
        let origin = point(bounds.left() + px(from), bounds.top() + px(cut));
        let place = Bounds::new(origin, size(px(to - from), px(height - cut * 2.0)));
        window.paint_quad(fill(place, color));
    };
    for (index, band) in bands.iter().enumerate() {
        let (from, to) = (edges[index], edges[index + 1]);
        let stripes = (((to - from) / STRIPE).round() as usize).clamp(1, TINTS * 2);
        let step = (to - from) / stripes as f32;
        for stripe in 0..stripes {
            let color = if stripes < 3 { band.whole } else { band.tints[stripe % TINTS] };
            let (from, to) = (from + step * stripe as f32, from + step * (stripe + 1) as f32);
            if from < radius || to > width - radius {
                // Dans un coin : par demi-points, l'arrondi se lit comme une courbe.
                let mut x = from;
                while x < to {
                    let end = (x + 0.5).min(to);
                    column(x, end, color);
                    x = end;
                }
            } else {
                column(from, to, color);
            }
        }
    }
}

impl Render for Spectrum {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let open = self.open.value(theme::ease_out());
        if self.open.is_running() || self.grown.iter().any(|(_, tween)| tween.is_running()) {
            window.request_animation_frame();
        }
        let below = BELOW_CLOSED + (BELOW - BELOW_CLOSED) * open;
        let holder = div().relative().w_full().pt(px(ABOVE * open)).pb(px(below));
        if open <= 0.001 {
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
                    .child(t!("mue:library.reading", count = self.total))
            })
        });
        let strip = div()
            .id("library.spectrum")
            .children(bench::probe("library.spectrum"))
            .relative()
            .w_full()
            .h(px(HEIGHT * open))
            .rounded(px(RADIUS))
            .opacity(open)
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
        holder
            .child(div().relative().child(strip).children(self.name()))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_aimed_band_grows_and_the_whole_keeps_its_width() {
        let rest = edges(20, 57.0, &[]);
        assert_eq!((rest.len(), rest[0]), (21, 0.0));
        assert!((rest[20] - 1140.0).abs() < 0.1);
        let aimed = edges(20, 57.0, &[(4, 1.0)]);
        assert!((aimed[20] - 1140.0).abs() < 0.1);
        let ratio = (aimed[5] - aimed[4]) / (aimed[1] - aimed[0]);
        assert!((ratio - GROWN).abs() < 0.01, "{ratio}");
        // Mille titres d'un point : le trait visé se voit.
        let thousand = edges(1000, 1.14, &[(500, 1.0)]);
        assert!(thousand[501] - thousand[500] > 30.0);
        assert!((thousand[1000] - 1140.0).abs() < 0.2);
    }
}
