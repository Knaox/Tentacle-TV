//! LA GRANDE MASCOTTE des écrans d'entrée et d'incident (« Bonsoir. », « Perdu en mer. », « Le large ne
//! répond plus. ») : le poulpe de `brand/`, haut comme 128 % de la page, coupé en bas par la fenêtre.
//! Elle remplit la boîte de son parent ; ses pupilles suivent le pointeur, sans rien demander quand il
//! ne bouge pas. Une seule image en mémoire, rendue hors du fil de l'interface (`stock`).
//!
//! ```ignore
//! div().relative().h_full().child(great_mascot())
//! div().relative().h_full().child(great_mascot().dimmed(true))     // une panne : éteinte
//! ```
mod drawing;
mod stock;

use std::time::{Duration, Instant};

use gpui::{
    App, Bounds, ContentMask, Context, Corners, DispatchPhase, IntoElement, MouseMoveEvent, Pixels, RenderOnce, Rgba,
    Window, canvas, div, point, prelude::*, px, size,
};

use crate::{device, theme};
use drawing::{Placement, drawing, gaze};

/// Elle monte à sa place en arrivant (`in .42s`, la page de la maquette).
const RISE: Duration = Duration::from_millis(420);
const RISE_FROM: f32 = 28.0;
/// Le regard rejoint le pointeur en trois fois ce temps (`transform .18s`).
const GLANCE: f32 = 0.06;

#[derive(IntoElement, Default)]
pub struct GreatMascot {
    dimmed: bool,
}

pub fn great_mascot() -> GreatMascot {
    GreatMascot::default()
}

impl GreatMascot {
    /// Éteinte : le serveur ne répond pas.
    pub fn dimmed(mut self, dimmed: bool) -> Self {
        self.dimmed = dimmed;
        self
    }
}

/// Ce qu'un écran retient d'elle : depuis quand elle est là, où elle regarde.
struct Gaze {
    born: Option<Instant>,
    at: (f32, f32),
    target: (f32, f32),
    drawn: Instant,
}

impl Gaze {
    fn new(cx: &mut Context<Self>) -> Self {
        stock::hold(cx);
        cx.on_release(|_, cx| stock::release(cx)).detach();
        Self {
            born: None,
            at: (0.0, 0.0),
            target: (0.0, 0.0),
            drawn: Instant::now(),
        }
    }

    /// Avance le regard jusqu'à cette image ; vrai tant qu'il n'y est pas.
    fn advance(&mut self) -> bool {
        let elapsed = self.drawn.elapsed().as_secs_f32().min(0.05);
        self.drawn = Instant::now();
        let left = (self.target.0 - self.at.0, self.target.1 - self.at.1);
        if left.0.hypot(left.1) < 0.03 {
            self.at = self.target;
            return false;
        }
        let share = 1.0 - (-elapsed / GLANCE).exp();
        self.at = (self.at.0 + left.0 * share, self.at.1 + left.1 * share);
        true
    }
}

fn disc(center: gpui::Point<Pixels>, radius: f32, color: Rgba, window: &mut Window) {
    let bounds = Bounds::new(
        center - point(px(radius), px(radius)),
        size(px(radius * 2.0), px(radius * 2.0)),
    );
    window.paint_quad(gpui::fill(bounds, color).corner_radii(px(radius)));
}

impl RenderOnce for GreatMascot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let dim = self.dimmed;
        let state = window.use_keyed_state("great-mascot", cx, |_, cx| Gaze::new(cx));
        let still = device::reduced_motion();
        let watching = state.clone();
        let drawn = canvas(
            move |room, window, cx| {
                let placement = Placement::of(room);
                let density = placement.unit * window.scale_factor();
                stock::raster(placement.shown(room), density, dim, cx).map(|raster| (placement, raster))
            },
            move |room, ready, window, cx| {
                let Some((mut placement, raster)) = ready else { return };
                let (at, risen, moving) = watching.update(cx, |gaze, _| {
                    let born = *gaze.born.get_or_insert_with(Instant::now);
                    let risen = if still {
                        1.0
                    } else {
                        (born.elapsed().as_secs_f32() / RISE.as_secs_f32()).min(1.0)
                    };
                    let moving = gaze.advance();
                    (gaze.at, risen, moving)
                });
                placement.origin.y += px(RISE_FROM * (1.0 - theme::ease_out()(risen)));
                window.with_content_mask(Some(ContentMask { bounds: room }), |window| {
                    let bounds = raster.part.bounds(placement);
                    let _ = window.paint_image(bounds, bounds, Corners::default(), raster.image.clone(), 0, false);
                    for dot in &drawing().pupils {
                        let color = if dim {
                            let [r, g, b] = drawing::dimmed([dot.color.r, dot.color.g, dot.color.b]);
                            Rgba { r, g, b, a: 1.0 }
                        } else {
                            dot.color
                        };
                        let center = placement.at(dot.x + at.0, dot.y + at.1);
                        disc(center, dot.r * placement.unit, color, window);
                    }
                });
                if moving || risen < 1.0 {
                    window.request_animation_frame();
                }
                if !still {
                    follow_pointer(placement, watching, window);
                }
            },
        )
        .size_full();
        div().absolute().inset_0().child(drawn)
    }
}

/// Le pointeur bouge : les pupilles se tournent vers lui.
fn follow_pointer(placement: Placement, state: gpui::Entity<Gaze>, window: &mut Window) {
    window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
        let eyes = &drawing().eyes;
        if phase != DispatchPhase::Capture || eyes.len() != 2 {
            return;
        }
        let middle = placement.at((eyes[0].x + eyes[1].x) / 2.0, (eyes[0].y + eyes[1].y) / 2.0);
        let aim = (
            f32::from(event.position.x - middle.x),
            f32::from(event.position.y - middle.y),
        );
        let target = gaze(drawing(), aim, aim.0.hypot(aim.1));
        let before = state.read(cx).target;
        if (target.0 - before.0).hypot(target.1 - before.1) > 0.05 {
            state.update(cx, |gaze, cx| {
                gaze.target = target;
                gaze.drawn = Instant::now();
                cx.notify();
            });
        }
    });
}
