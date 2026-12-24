//! La PLACE du chat (`ChatOverlay.tsx`, `useChatPanelSize.ts`) : la bulle et le panneau se
//! DÉPLACENT librement sur tout l'écran, depuis la bulle ou l'en-tête du panneau (un clic sur la
//! bulle après un vrai glisser ne l'ouvre pas) ; le panneau, ancré en bas à droite, se
//! REDIMENSIONNE par la poignée de son coin supérieur gauche — tirer vers le haut et la gauche
//! l'agrandit —, borné à 300-560 × 300-760 et jamais plus grand que la fenêtre.
//! Clic ou glisser : la règle du moteur (`WtChatPress`) — rien ne bouge sous le seuil, et c'est au
//! RELÂCHER que la bulle s'ouvre (K-12 : l'appui posait la surface de capture, qui cachait la bulle
//! à son propre clic, et un tremblement d'un point la déplaçait).
//! Écarts : la taille n'est pas gardée d'un lancement à l'autre (`wt_chat_panel_size`), et le
//! rappel dans la fenêtre se fait d'un coup (pas le ressort de 0,3 s).
use gpui::{
    Context, Div, InteractiveElement, MouseButton, MouseDownEvent, MouseMoveEvent, Pixels, Point, Size, Styled, Window,
    div, point, px, size,
};
use tentacle_client::{WtChatPress, WtChatPressEnd};

use super::Chat;

const MIN_W: f32 = 300.0;
const MAX_W: f32 = 560.0;
const MIN_H: f32 = 300.0;
const MAX_H: f32 = 760.0;

/// La bulle : dans la marge de la page (`page::PAD_RIGHT`, la barre de défilement au bord), puis traînée ailleurs.
const DOCKED: f32 = 34.0;
const FREE: f32 = 52.0;
const DOCK_RIGHT: f32 = 8.0 + (40.0 - DOCKED) / 2.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum GrabKind {
    Move,
    Resize,
}

#[derive(Clone, Copy)]
pub(super) struct Grab {
    kind: GrabKind,
    press: WtChatPress,
    /// Un clic (sans glisser) ouvre le panneau : l'appui vient de la bulle.
    opens: bool,
    offset: Point<Pixels>,
    size: Size<Pixels>,
}

/// La place gardée par le chat.
pub(super) struct Placement {
    /// Le déplacement depuis l'ancre (bas droite) : x positif vers la droite, y vers le bas.
    pub offset: Point<Pixels>,
    pub size: Size<Pixels>,
    pub grab: Option<Grab>,
}

impl Default for Placement {
    fn default() -> Self {
        Self {
            offset: point(px(0.0), px(0.0)),
            size: size(px(super::PANEL_W), px(super::PANEL_H)),
            grab: None,
        }
    }
}

impl Placement {
    /// La bulle est-elle rangée au bord ? D'office, et de nouveau quand on l'y ramène ; sa hauteur est celle qu'on veut.
    fn docked(&self) -> bool {
        self.offset.x >= px(0.0)
    }

    /// Son côté.
    pub fn side(&self) -> f32 {
        if self.docked() { DOCKED } else { FREE }
    }

    /// Le bord droit de la bulle, ou du panneau ouvert.
    pub fn right(&self, open: bool) -> Pixels {
        if !open && self.docked() {
            px(DOCK_RIGHT)
        } else {
            px(super::RIGHT) - self.offset.x
        }
    }
}

fn clamp_size(wanted: Size<Pixels>, window: Size<Pixels>) -> Size<Pixels> {
    let max_w = px(MAX_W).min(window.width - px(40.0)).max(px(MIN_W));
    // Le bas du lecteur dessous, son en-tête (et les visages du groupe) dessus : le panneau ne passe pas sous eux.
    let max_h = px(MAX_H).min(window.height - px(270.0)).max(px(MIN_H));
    size(
        wanted.width.max(px(MIN_W)).min(max_w),
        wanted.height.max(px(MIN_H)).min(max_h),
    )
}

impl Chat {
    /// Le geste commence (bulle, en-tête ou poignée) ; `opens` : un clic ouvre le panneau (la bulle).
    pub(super) fn grab(&mut self, kind: GrabKind, opens: bool, event: &MouseDownEvent, cx: &mut Context<Self>) {
        self.place.grab = Some(Grab {
            kind,
            press: WtChatPress::start(
                f64::from(f32::from(event.position.x)),
                f64::from(f32::from(event.position.y)),
            ),
            opens,
            // La bulle rangée part de sous la main, à sa pleine taille.
            offset: if opens && self.place.docked() {
                point(
                    px(super::RIGHT + FREE / 2.0 - DOCK_RIGHT - DOCKED / 2.0),
                    self.place.offset.y,
                )
            } else {
                self.place.offset
            },
            size: self.place.size,
        });
        cx.stop_propagation();
        cx.notify();
    }

    fn follow(&mut self, event: &MouseMoveEvent, window: &Window, cx: &mut Context<Self>) {
        let Some(grab) = self.place.grab.as_mut() else { return };
        // Le relâcher a pu arriver avant la surface de capture : plus de bouton enfoncé, le geste est fini.
        if event.pressed_button != Some(MouseButton::Left) {
            self.release(window, cx);
            return;
        }
        let at = event.position;
        // Sous le seuil, rien ne bouge : l'appui peut encore être un clic.
        let Some((dx, dy)) = grab.press.moved(f64::from(f32::from(at.x)), f64::from(f32::from(at.y))) else {
            return;
        };
        let delta = point(px(dx as f32), px(dy as f32));
        let grab = *grab;
        match grab.kind {
            GrabKind::Move => self.place.offset = grab.offset + delta,
            GrabKind::Resize => {
                let wanted = size(grab.size.width - delta.x, grab.size.height - delta.y);
                self.place.size = clamp_size(wanted, window.viewport_size());
            }
        }
        cx.notify();
    }

    pub(super) fn release(&mut self, window: &Window, cx: &mut Context<Self>) {
        // Relâché sans glisser, sur la bulle : c'est le clic qui ouvre le panneau.
        if self
            .place
            .grab
            .take()
            .is_some_and(|grab| grab.opens && grab.press.end() == WtChatPressEnd::Click)
        {
            self.set_open(true, cx);
        }
        // Rappel dans la fenêtre (marge 8) : l'ancre est à `right`, `bottom` ; la bulle garde au moins
        // 48 visibles.
        let viewport = window.viewport_size();
        let min_x = -(viewport.width - px(super::RIGHT) - px(56.0));
        let min_y = -(viewport.height - px(super::BOTTOM) - px(56.0));
        self.place.offset = point(
            self.place.offset.x.max(min_x).min(px(super::RIGHT - 8.0)),
            self.place.offset.y.max(min_y).min(px(super::BOTTOM - 8.0)),
        );
        cx.notify();
    }

    /// Pendant un geste : une surface invisible sur toute la fenêtre suit le pointeur jusqu'au lâcher.
    pub(super) fn capture(&self, cx: &mut Context<Self>) -> Option<Div> {
        self.place.grab.is_some().then(|| {
            div()
                .absolute()
                .inset_0()
                .occlude()
                .cursor(if matches!(self.place.grab.map(|g| g.kind), Some(GrabKind::Resize)) {
                    gpui::CursorStyle::ResizeUpLeftDownRight
                } else {
                    gpui::CursorStyle::ClosedHand
                })
                .on_mouse_move(cx.listener(|chat, event: &MouseMoveEvent, window, cx| chat.follow(event, window, cx)))
                .on_mouse_up(
                    MouseButton::Left,
                    cx.listener(|chat, _, window, cx| chat.release(window, cx)),
                )
        })
    }

    /// La poignée du coin supérieur gauche du panneau (14 × 14).
    pub(super) fn resize_handle(&self, cx: &mut Context<Self>) -> Div {
        div()
            .absolute()
            .top_0()
            .left_0()
            .size(px(14.0))
            .cursor(gpui::CursorStyle::ResizeUpLeftDownRight)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|chat, event: &MouseDownEvent, _, cx| chat.grab(GrabKind::Resize, false, event, cx)),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bubble_stays_in_the_margin_until_one_pulls_it_out() {
        let mut place = Placement::default();
        let margin = f32::from(tentacle_gpui_kit::page::PAD_RIGHT) + tentacle_gpui_kit::page::SCROLLBAR_WIDTH;
        let left = f32::from(place.right(false)) + place.side();
        assert!(left < margin, "rien de la page n'est dessous");
        assert_eq!(f32::from(place.right(true)), super::super::RIGHT);
        place.offset = point(px(-200.0), px(40.0));
        assert_eq!((place.side(), f32::from(place.right(false))), (FREE, 228.0));
        // Ramenée au bord, elle s'y range, à la hauteur où on la laisse.
        place.offset.x = px(12.0);
        assert_eq!(place.side(), DOCKED);
    }
}
