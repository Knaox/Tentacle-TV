//! Le PiP ANCRÉ de Linux, côté vue : la fenêtre de la vue est un popup qui COUVRE la fenêtre de
//! l'application ; la vue n'y dessine qu'une CARTE (le cadre et les boutons, la vidéo dessous), à
//! la place que le lecteur lui dit — tout le reste est transparent et laisse passer la souris
//! (zone de saisie : la carte seule). La main PORTE la carte : un appui sur l'image qui bouge de
//! plus de quelques points la déplace, librement, dans la fenêtre ; le lecteur la garde dans la
//! zone de la page et pose l'image et la carte ensemble (`video/pip_docked.rs`). Le pointeur est
//! relatif au popup, qui ne bouge pas : la place demandée est exacte, sans attendre personne.

use std::time::Duration;

use gpui::{
    AnyElement, Bounds, Context, Div, IntoElement, MouseButton, MouseMoveEvent, ParentElement, Pixels, Point, Stateful,
    Styled, Window, div,
};
use tentacle_gpui_kit::motion;

use super::PipSignal;
use super::view::{PipView, tailwind};

/// Le cadre paraît autour de l'image posée, s'efface quand elle repart.
const PRESENCE: Duration = Duration::from_millis(140);
/// En deçà, un appui reste un clic (le double clic « revenir au lecteur » ne déplace rien).
const CARRY_SLOP: f32 = 4.0;

/// La main porte la carte : où elle a appuyé, où était la carte, et si elle a bougé.
#[derive(Clone, Copy, Debug)]
struct Carry {
    from: Point<Pixels>,
    origin: Point<Pixels>,
    moved: bool,
}

/// La carte du PiP ancré dans sa fenêtre.
#[derive(Default)]
pub(crate) struct Card {
    /// Sa place dans le popup (qui couvre la fenêtre de l'application) ; `None` : flottante, la
    /// vue EST sa fenêtre.
    pub(crate) bounds: Option<Bounds<Pixels>>,
    /// La zone de saisie déjà posée sur la fenêtre.
    region: Option<Bounds<Pixels>>,
    carry: Option<Carry>,
}

impl PipView {
    /// Le lecteur pose la carte en `bounds`.
    pub(crate) fn set_card(&mut self, bounds: Bounds<Pixels>, cx: &mut Context<Self>) {
        if self.card.bounds != Some(bounds) {
            self.card.bounds = Some(bounds);
            cx.notify();
        }
    }

    /// La taille de ce que la vue dessine : la carte, sinon sa fenêtre.
    pub(super) fn card_size(&self, window: &Window) -> (f64, f64) {
        let size = self.face_size(window);
        (f64::from(f32::from(size.width)), f64::from(f32::from(size.height)))
    }

    /// Un point de la fenêtre, dans le repère de la carte.
    pub(super) fn local(&self, at: Point<Pixels>) -> (f64, f64) {
        let origin = self.card.bounds.map(|card| card.origin).unwrap_or_default();
        (
            f64::from(f32::from(at.x - origin.x)),
            f64::from(f32::from(at.y - origin.y)),
        )
    }

    /// Un appui sur l'image d'une carte ancrée : la main la portera si elle bouge.
    pub(super) fn begin_carry(&mut self, at: Point<Pixels>) {
        self.card.carry = self.card.bounds.map(|card| Carry {
            from: at,
            origin: card.origin,
            moved: false,
        });
    }

    /// La main bouge, bouton tenu : la place qu'elle demande part au lecteur.
    pub(super) fn on_carry_move(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        let Some(mut carry) = self.card.carry else { return };
        if event.pressed_button != Some(MouseButton::Left) {
            return self.end_carry(cx); // le lâcher s'est perdu
        }
        let (dx, dy) = (event.position.x - carry.from.x, event.position.y - carry.from.y);
        if !carry.moved && f32::from(dx).abs().max(f32::from(dy).abs()) < CARRY_SLOP {
            return;
        }
        carry.moved = true;
        self.card.carry = Some(carry);
        self.signal(PipSignal::Carry(
            f64::from(f32::from(carry.origin.x + dx)),
            f64::from(f32::from(carry.origin.y + dy)),
        ));
    }

    /// Le bouton est lâché : la carte reste où elle est, sa place est retenue.
    pub(super) fn end_carry(&mut self, cx: &mut Context<Self>) {
        if self.card.carry.take().is_some_and(|carry| carry.moved) {
            self.signal(PipSignal::Dropped);
            cx.notify();
        }
    }

    /// La racine de la vue sous Linux : ses bords tirables, son effacement pendant l'envol de
    /// l'image, et — ancrée — sa place de carte dans le popup, avec la zone de saisie qui va avec.
    pub(super) fn linux_root(
        &mut self,
        root: Stateful<Div>,
        level: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let present = motion::transition("pip.present", !self.flying, PRESENCE, tailwind(), window, cx);
        let root = self.with_grips(root, level, window, cx).opacity(present);
        let Some(card) = self.card.bounds else {
            return root.into_any_element();
        };
        if self.card.region != Some(card) {
            // Hors de la carte, la souris est à l'application (dessous).
            window.set_input_region(Some(&[card]));
            self.card.region = Some(card);
        }
        let placed = root
            .absolute()
            .left(card.origin.x)
            .top(card.origin.y)
            .w(card.size.width)
            .h(card.size.height);
        div().size_full().child(placed).into_any_element()
    }
}
