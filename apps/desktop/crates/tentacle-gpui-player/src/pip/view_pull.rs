//! Les BORDS TIRABLES de la fenêtre PiP sous Linux. Une fenêtre en superposition (`layer-shell`)
//! n'a ni bordure ni redimensionnement du compositeur : la poignée est à nous. Les deux bords
//! d'en face du coin tenu (et leur coin) sont des zones de saisie — la marge du cadre et quelques
//! points dans l'image, en deçà des boutons —, au curseur de redimensionnement ; survolée, la
//! fenêtre éclaire son coin libre. La main est suivie dans TOUTE la fenêtre et hors d'elle
//! (Wayland la lui garde pendant l'appui) ; la taille qu'elle demande part au lecteur, qui tient le
//! ratio et les bornes (`resize.rs`) et change la taille de la fenêtre (`video/pip_linux.rs`).
//!
//! UNE taille par image présentée. La position du pointeur est relative à la fenêtre telle que le
//! COMPOSITEUR la pose ; la taille de GPUI, elle, change dès la demande, une image avant. Entre
//! les deux, un mouvement lu avec la nouvelle taille et l'ancienne origine redemande le même écart
//! — à 250 Hz, quatre fois par image : la taille oscillait d'une borne à l'autre (mesuré, souris
//! rapide). Tant qu'une taille demandée n'est pas à l'écran, les mouvements sont donc écartés.

use std::time::Duration;

use gpui::{
    AnyElement, Context, CursorStyle, DispatchPhase, Div, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    MouseExitEvent, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, PlatformInput, Point, Stateful,
    StatefulInteractiveElement, Styled, WeakEntity, Window, canvas, div, point, px,
};
use tentacle_gpui_kit::motion;
use tentacle_gpui_kit::theme::hex_alpha;

use super::PipSignal;
use super::resize::{Grip, Lead, Pull};
use super::view::{PipView, tailwind};

/// La bande de saisie déborde de ce nombre de points DANS l'image (les boutons commencent à 8).
const INNER_BAND: f64 = 6.0;
/// Sur une bande, le coin se saisit jusqu'à cette distance de l'image (au-delà : le bord seul).
const CORNER_REACH: f64 = 28.0;
/// Le coin éclairé s'étend de ce nombre de points le long de chaque bord.
const LIT_RUN: f64 = 22.0;
const LIGHT: Duration = Duration::from_millis(160);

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

impl PipView {
    /// La largeur de la bande de saisie, du bord de la fenêtre vers l'image, et la portée du coin.
    fn band(&self) -> (f64, f64) {
        let inset = self.frame.inset();
        (inset + INNER_BAND, inset + CORNER_REACH)
    }

    /// La fenêtre vient de PRENDRE une autre taille (GPUI l'applique au tour qui suit la demande,
    /// son prochain dépôt la porte) : le lecteur y range l'image — jamais avant, elle ne devance
    /// pas son cadre.
    pub(crate) fn watch_size(&self, window: &mut Window, cx: &mut Context<Self>) {
        cx.observe_window_bounds(window, |view, window, cx| {
            let (width, height) = size_of(window);
            let scale = f64::from(window.scale_factor());
            view.signal(PipSignal::Configured(width, height, scale));
            // Cette taille sera à l'écran quand l'image qui la porte (la suivante) aura été
            // présentée : le rappel d'image d'après le dit.
            view.sizes.0 += 1;
            let (asked, view) = (view.sizes.0, cx.weak_entity());
            window.on_next_frame(move |window, _| {
                window.on_next_frame(move |_, cx| {
                    let _ = view.update(cx, |view, _| view.sizes.1 = view.sizes.1.max(asked));
                });
            });
        })
        .detach();
    }

    /// Toute taille demandée est-elle à l'écran ? (le pointeur dit alors vrai)
    fn size_shown(&self) -> bool {
        self.sizes.0 == self.sizes.1
    }

    /// Les zones de saisie, le coin éclairé et le suivi de la main, posés sur la vue.
    pub(super) fn with_grips(
        &self,
        root: Stateful<Div>,
        level: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        if !self.grips.any() {
            return root;
        }
        let hot = self.grip_hot || self.pull.is_some();
        let lit = motion::transition("pip.grip", hot, LIGHT, tailwind(), window, cx);
        root.children(self.lit_corner(level.max(lit) * (0.5 + 0.5 * lit), window))
            .children(self.grip_zones(cx))
            .child(pointer_watch(cx.weak_entity()))
    }

    /// Une zone par bord libre, puis les deux bras du coin par-dessus : le curseur dit le geste.
    fn grip_zones(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let (band, reach) = self.band();
        let (band, reach) = (px(band as f32), px(reach as f32));
        let grips = self.grips;
        let zone = |name: &'static str, grip: Grip, cx: &mut Context<Self>| {
            div()
                .id(name)
                .absolute()
                .cursor(cursor_of(grip))
                .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                    this.grip_hot = *hovered;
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
        let corner = self.grips.corner().filter(|_| opacity > 0.0)?;
        let (width, height) = self.card_size(window);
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

    /// L'appui sur une zone : le tirage commence (la surface dessous ne glisse pas la fenêtre).
    fn on_grip_down(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        cx.stop_propagation();
        let (band, reach) = self.band();
        let (at, size) = (self.local(event.position), self.card_size(window));
        if let Some(grip) = self.grips.at(at, size, band, reach) {
            self.pull = Some(Pull::start(grip, at, size));
            cx.notify();
        }
    }

    /// La main bouge, bouton tenu : la taille qu'elle demande part au lecteur.
    fn on_pull_move(&mut self, event: &MouseMoveEvent, window: &mut Window, cx: &mut Context<Self>) {
        let Some(pull) = self.pull else { return };
        if event.pressed_button != Some(MouseButton::Left) {
            // Le lâcher s'est perdu (hors de la fenêtre) : le tirage est fini.
            return self.end_pull(cx);
        }
        if self.size_shown() {
            self.ask(pull, event.position, window);
        }
    }

    /// La taille que la main demande, pointeur en `at`, part au lecteur.
    fn ask(&mut self, pull: Pull, at: Point<Pixels>, window: &Window) {
        let (width, height) = pull.proposed(self.local(at), self.card_size(window));
        let lead: Lead = pull.grip.lead();
        self.pulled = true;
        self.signal(PipSignal::Pull { lead, width, height });
    }

    fn on_pull_up(&mut self, event: &MouseUpEvent, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(pull) = self.pull {
            // Le lâcher dit où la main s'est arrêtée (les derniers mouvements ont pu être écartés).
            if self.pulled && self.size_shown() {
                self.ask(pull, event.position, window);
            }
            self.end_pull(cx);
        }
    }

    /// Le tirage est fini ; la main a bougé : la largeur choisie est à retenir (un simple appui
    /// sur un bord ne choisit rien).
    fn end_pull(&mut self, cx: &mut Context<Self>) {
        self.pull = None;
        if std::mem::take(&mut self.pulled) {
            self.signal(PipSignal::ResizeEnded);
        }
        cx.notify();
    }
}

/// Le pointeur de TOUTE la fenêtre pendant un tirage : la main sort des zones de saisie dès le
/// premier point, et de la fenêtre quand elle l'agrandit — les écoutes d'un élément s'y tairaient.
fn pointer_watch(view: WeakEntity<PipView>) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |_, (), window, _| {
            let on_move = view.clone();
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                if phase == DispatchPhase::Capture {
                    let _ = on_move.update(cx, |view, cx| {
                        view.on_pull_move(event, window, cx);
                        view.on_carry_move(event, cx);
                    });
                }
            });
            let on_up = view.clone();
            window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                if phase == DispatchPhase::Capture && event.button == MouseButton::Left {
                    let _ = on_up.update(cx, |view, cx| {
                        view.on_pull_up(event, window, cx);
                        view.end_carry(cx);
                    });
                }
            });
            // Le pointeur QUITTE la fenêtre. GPUI garde alors sa dernière position — dans la carte —
            // et redit ses éléments « survolés » à l'image suivante : les commandes, le coin éclairé
            // et l'infobulle d'un bouton restaient affichés (constaté le 04/12, dans les deux modes).
            // Un mouvement factice, loin dehors, lui dit où le pointeur n'est plus.
            window.on_mouse_event(move |event: &MouseExitEvent, phase, window, cx| {
                if phase == DispatchPhase::Capture {
                    let gone = PlatformInput::MouseMove(MouseMoveEvent {
                        position: point(px(-10_000.0), px(-10_000.0)),
                        pressed_button: None,
                        modifiers: event.modifiers,
                    });
                    window.defer(cx, move |window, cx| {
                        let _ = window.dispatch_event(gone, cx);
                    });
                }
            });
        },
    )
    .absolute()
    .size_full()
}
