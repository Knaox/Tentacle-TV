//! La MAIN sur la fenêtre PiP de macOS (04/12/2026, K-8 et K-10). Ancrée, un appui sur l'image
//! qui bouge de quelques points PORTE la carte dans la fenêtre de l'application ; dans les deux
//! modes, les deux bords d'en face du coin tenu (et leur coin) se TIRENT — des zones de saisie au
//! curseur de redimensionnement, le coin libre éclairé au survol (comme sous Linux,
//! `view_pull.rs`). La place et la taille demandées partent au lecteur, qui tient la zone, le
//! ratio et les bornes (`macos_docked.rs`).
//!
//! La main est suivie par le pointeur À L'ÉCRAN (`macos_geometry::pointer`), jamais par la
//! position de l'évènement : la fenêtre bouge ou grandit sous elle, avec un tour de retard, et
//! GPUI rejoue le dernier mouvement tant que le bouton est tenu — un écart relu dans la fenêtre
//! se redemanderait à chaque image.

use std::time::Duration;

use gpui::{
    AnyElement, Context, CursorStyle, DispatchPhase, Div, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, Point, Stateful, StatefulInteractiveElement, Styled,
    WeakEntity, Window, canvas, div, px,
};
use tentacle_gpui_kit::motion;
use tentacle_gpui_kit::theme::hex_alpha;

use super::PipSignal;
use super::macos_geometry::pointer;
use super::resize::{Grip, Grips};
use super::view::{PipView, tailwind};

/// En deçà, un appui reste un clic (le double clic « revenir au lecteur » ne déplace rien).
const CARRY_SLOP: f64 = 4.0;
/// La bande de saisie déborde de ce nombre de points DANS l'image (les boutons commencent à 8).
const INNER_BAND: f64 = 6.0;
/// Sur une bande, le coin se saisit jusqu'à cette distance de l'image (au-delà : le bord seul).
const CORNER_REACH: f64 = 28.0;
/// Le coin éclairé s'étend de ce nombre de points le long de chaque bord.
const LIT_RUN: f64 = 22.0;
const LIGHT: Duration = Duration::from_millis(160);

/// Ce que la main fait : elle porte la carte (où le pointeur a appuyé à l'écran, et dans la
/// fenêtre), ou tire un bord (le pointeur et la taille de la fenêtre à l'appui).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Gesture {
    Carry {
        from: (f64, f64),
        grab: (f64, f64),
    },
    Pull {
        grip: Grip,
        from: (f64, f64),
        start: (f64, f64),
    },
}

/// La main sur la fenêtre PiP.
#[derive(Default)]
pub(crate) struct Hand {
    /// Les bords que la main peut tirer (ceux d'en face du coin tenu) — dits par le lecteur.
    pub(crate) grips: Grips,
    gesture: Option<Gesture>,
    /// La main a bougé pendant le geste, et ce qu'elle a demandé en dernier.
    asked: Option<(f64, f64)>,
    /// Le pointeur est sur une zone de saisie.
    hot: bool,
}

fn points(at: Point<Pixels>) -> (f64, f64) {
    (f64::from(f32::from(at.x)), f64::from(f32::from(at.y)))
}

fn size_of(window: &Window) -> (f64, f64) {
    let size = window.viewport_size();
    (f64::from(f32::from(size.width)), f64::from(f32::from(size.height)))
}

fn cursor_of(grip: Grip) -> CursorStyle {
    match grip {
        Grip::Left | Grip::Right => CursorStyle::ResizeLeftRight,
        Grip::Top | Grip::Bottom => CursorStyle::ResizeUpDown,
        Grip::TopLeft | Grip::BottomRight => CursorStyle::ResizeUpLeftDownRight,
        Grip::TopRight | Grip::BottomLeft => CursorStyle::ResizeUpRightDownLeft,
    }
}

/// La taille de FENÊTRE que demande une main partie de `from`, arrivée en `now`, sur `grip`.
fn pulled(grip: Grip, start: (f64, f64), from: (f64, f64), now: (f64, f64)) -> (f64, f64) {
    let side = |near: bool, far: bool| f64::from(i8::from(far) - i8::from(near));
    (
        start.0 + side(grip.left(), grip.right()) * (now.0 - from.0),
        start.1 + side(grip.top(), grip.bottom()) * (now.1 - from.1),
    )
}

impl PipView {
    /// La largeur de la bande de saisie, du bord de la fenêtre vers l'image, et la portée du coin.
    fn band(&self) -> (f64, f64) {
        let inset = self.frame.inset();
        (inset + INNER_BAND, inset + CORNER_REACH)
    }

    /// Un appui sur l'image d'une carte ancrée : la main la portera si elle bouge.
    pub(super) fn begin_carry(&mut self, at: Point<Pixels>) {
        self.hand.asked = None;
        self.hand.gesture = pointer().map(|from| Gesture::Carry { from, grab: points(at) });
    }

    /// L'appui sur une zone de saisie : le tirage commence (la surface dessous ne porte rien).
    fn on_grip_down(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        cx.stop_propagation();
        let ((band, reach), size) = (self.band(), size_of(window));
        let grip = self.hand.grips.at(points(event.position), size, band, reach);
        self.hand.asked = None;
        self.hand.gesture = grip.zip(pointer()).map(|(grip, from)| Gesture::Pull {
            grip,
            from,
            start: size,
        });
        cx.notify();
    }

    /// La main bouge, bouton tenu : ce qu'elle demande part au lecteur (une fois par demande).
    fn on_hand_move(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        let (Some(gesture), Some(now)) = (self.hand.gesture, pointer()) else {
            return;
        };
        if event.pressed_button != Some(MouseButton::Left) {
            return self.end_gesture(cx); // le lâcher s'est perdu
        }
        let (ask, signal) = match gesture {
            Gesture::Carry { from, grab } => {
                let still = (now.0 - from.0).abs().max((now.1 - from.1).abs()) < CARRY_SLOP;
                if self.hand.asked.is_none() && still {
                    return;
                }
                let to = (now.0 - grab.0, now.1 - grab.1);
                (to, PipSignal::Carry(to.0, to.1))
            }
            Gesture::Pull { grip, from, start } => {
                let (width, height) = pulled(grip, start, from, now);
                let lead = grip.lead();
                ((width, height), PipSignal::Pull { lead, width, height })
            }
        };
        if self.hand.asked.replace(ask) != Some(ask) {
            self.signal(signal);
        }
    }

    /// Le bouton est lâché : la main a bougé — la place (carte portée) ou la taille (bord tiré)
    /// choisie est à retenir ; un simple appui ne choisit rien.
    fn end_gesture(&mut self, cx: &mut Context<Self>) {
        let moved = self.hand.asked.take().is_some();
        match self.hand.gesture.take() {
            Some(Gesture::Carry { .. }) if moved => self.signal(PipSignal::Dropped),
            Some(Gesture::Pull { .. }) if moved => self.signal(PipSignal::ResizeEnded),
            _ => {}
        }
        cx.notify();
    }

    /// La racine de la vue sous macOS : ses zones de saisie, son coin éclairé, le suivi de la main.
    pub(super) fn mac_root(
        &mut self,
        root: Stateful<Div>,
        level: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        // Le pointeur sorti du PiP : GPUI ressurvolait la vue à l'image suivante (dernière place
        // gardée) — les commandes revenaient, et le PiP, tenu pour survolé, ne disait plus à la
        // page qu'on y entrait (`PointerIn`) : la carte quittée sous lui lançait son aperçu (06/12).
        let root = root.child(tentacle_gpui_kit::pointer_leave::leave_watch());
        if !self.hand.grips.any() {
            return root.child(pointer_watch(cx.weak_entity()));
        }
        let hot = self.hand.hot || matches!(self.hand.gesture, Some(Gesture::Pull { .. }));
        let lit = motion::transition("pip.grip", hot, LIGHT, tailwind(), window, cx);
        root.children(self.lit_corner(level.max(lit) * (0.5 + 0.5 * lit), window))
            .children(self.grip_zones(cx))
            .child(pointer_watch(cx.weak_entity()))
    }

    /// Une zone par bord libre, puis les deux bras du coin par-dessus : le curseur dit le geste.
    fn grip_zones(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let (band, reach) = self.band();
        let (band, reach) = (px(band as f32), px(reach as f32));
        let grips = self.hand.grips;
        let zone = |name: &'static str, grip: Grip, cx: &mut Context<Self>| {
            div()
                .id(name)
                .absolute()
                .cursor(cursor_of(grip))
                .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                    this.hand.hot = *hovered;
                    cx.notify();
                }))
                .on_mouse_down(MouseButton::Left, cx.listener(Self::on_grip_down))
        };
        let mut zones = Vec::new();
        if grips.left || grips.right {
            let grip = if grips.left { Grip::Left } else { Grip::Right };
            let side = zone("pip.grip.x", grip, cx).top_0().bottom_0().w(band);
            zones.push(if grips.left { side.left_0() } else { side.right_0() }.into_any_element());
        }
        if grips.top || grips.bottom {
            let grip = if grips.top { Grip::Top } else { Grip::Bottom };
            let side = zone("pip.grip.y", grip, cx).left_0().right_0().h(band);
            zones.push(if grips.top { side.top_0() } else { side.bottom_0() }.into_any_element());
        }
        if let Some(corner) = grips.corner() {
            for (name, w, h) in [("pip.grip.cx", reach, band), ("pip.grip.cy", band, reach)] {
                let arm = zone(name, corner, cx).w(w).h(h);
                let arm = if corner.left() { arm.left_0() } else { arm.right_0() };
                zones.push(if corner.top() { arm.top_0() } else { arm.bottom_0() }.into_any_element());
            }
        }
        zones
    }

    /// Le coin libre du cadre, éclairé : un arc blanc de deux points qui épouse le liseré (le même
    /// anneau que le cadre, vu par une lucarne posée sur le coin). Rien qui reçoive la souris.
    fn lit_corner(&self, opacity: f32, window: &Window) -> Option<Div> {
        let corner = self.hand.grips.corner().filter(|_| opacity > 0.0)?;
        let (width, height) = size_of(window);
        let (outer, _) = self.frame.radii();
        let edge = (self.frame.shadow - 1.0).max(0.0);
        let port = px((self.frame.inset() + LIT_RUN) as f32);
        let ring = div()
            .absolute()
            .w(px((width - 2.0 * edge) as f32))
            .h(px((height - 2.0 * edge) as f32))
            .rounded(px((outer + 1.0) as f32))
            .border(px(2.0))
            .border_color(hex_alpha(0xFFFFFF, 0.92));
        let ring = if corner.left() {
            ring.left(px(edge as f32))
        } else {
            ring.right(px(edge as f32))
        };
        let ring = if corner.top() {
            ring.top(px(edge as f32))
        } else {
            ring.bottom(px(edge as f32))
        };
        let view = div()
            .absolute()
            .w(port)
            .h(port)
            .overflow_hidden()
            .opacity(opacity.clamp(0.0, 1.0));
        let view = if corner.left() { view.left_0() } else { view.right_0() };
        let view = if corner.top() { view.top_0() } else { view.bottom_0() };
        Some(view.child(ring))
    }
}

/// Le pointeur de TOUTE la fenêtre pendant un geste : la main sort des zones de saisie dès le
/// premier point, et de la fenêtre quand elle la porte ou l'agrandit (AppKit garde le glisser à
/// la vue de l'appui) — les écoutes d'un élément s'y tairaient.
fn pointer_watch(view: WeakEntity<PipView>) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |_, (), window, _| {
            let on_move = view.clone();
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                if phase == DispatchPhase::Capture {
                    let _ = on_move.update(cx, |view, cx| view.on_hand_move(event, cx));
                }
            });
            window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                if phase == DispatchPhase::Capture && event.button == MouseButton::Left {
                    let _ = view.update(cx, |view, cx| view.end_gesture(cx));
                }
            });
        },
    )
    .absolute()
    .size_full()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pulled_edge_asks_for_what_the_hand_travelled() {
        let (start, from) = ((496.0, 286.0), (1000.0, 600.0));
        // Le coin haut-gauche tiré de 40 points vers la gauche et 10 vers le haut : la fenêtre grandit.
        assert_eq!(pulled(Grip::TopLeft, start, from, (960.0, 590.0)), (536.0, 296.0));
        // Le bord droit seul : la hauteur demandée ne change pas (le ratio la mènera).
        assert_eq!(pulled(Grip::Right, start, from, (1030.0, 700.0)), (526.0, 286.0));
        // Le bas tiré vers le haut : la fenêtre rétrécit.
        assert_eq!(pulled(Grip::Bottom, start, from, (1000.0, 580.0)), (496.0, 266.0));
        // Une main immobile ne demande rien de plus.
        assert_eq!(pulled(Grip::BottomRight, start, from, from), start);
    }
}
