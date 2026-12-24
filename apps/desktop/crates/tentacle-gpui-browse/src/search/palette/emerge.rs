//! LA PALETTE SORT DE SON BOUTON, et y rentre : « Rechercher », dans la colonne, devient la feuille. Sans bouton à
//! l'écran (une page qui l'ouvre avec sa saisie), elle paraît sur place.
//!
//! Le champ écoute dès l'image de l'appui : elle ne fait jamais attendre une frappe. Fermée, elle a déjà rendu le
//! clavier et la souris à la page ; ce qu'on voit rentrer n'est plus qu'une image.
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gpui::{App, Bounds, Div, EntityId, IntoElement, Pixels, Window, canvas, div, prelude::*};
use tentacle_gpui_kit::motion::mover::{self, Go, Mover, Pose, mover};
use tentacle_gpui_kit::motion::spring::{SHEET, slowed};

use super::{Open, Palette};

/// Le temps qu'elle met à rentrer, avant de ne plus être dessinée.
const WITHDRAWS: Duration = Duration::from_millis(260);

/// Partagé entre la palette et ce qui la tient : elle se ferme souvent depuis l'un de ses propres gestes, où l'on ne peut
/// pas la retoucher.
#[derive(Clone)]
pub(super) struct Emerge(Rc<Emerging>);

struct Emerging {
    palette: EntityId,
    anchor: Option<Bounds<Pixels>>,
    key: u64,
    /// Elle n'a pas encore été posée : la première mise en place dit d'où elle part.
    fresh: Cell<bool>,
    /// Sa place, posée.
    sheet: Cell<Bounds<Pixels>>,
    leaving: Cell<bool>,
}

impl Emerge {
    pub fn from(anchor: Option<Bounds<Pixels>>, palette: EntityId) -> Self {
        Self(Rc::new(Emerging {
            palette,
            anchor,
            key: mover::key(("palette", palette)),
            fresh: Cell::new(true),
            sheet: Cell::default(),
            leaving: Cell::new(false),
        }))
    }

    fn veil(&self) -> u64 {
        mover::key((self.0.key, "veil"))
    }

    /// Fermée : ce qu'on en voit n'est plus qu'une image.
    pub fn leaving(&self) -> bool {
        self.0.leaving.get()
    }

    /// Elle rentre dans son bouton, puis s'en va.
    pub fn withdraw(&self, window: &mut Window, cx: &mut App) {
        self.0.leaving.set(true);
        let to = on_the_button(self.0.anchor, self.0.sheet.get());
        let (key, veil, palette) = (self.0.key, self.veil(), self.0.palette);
        mover::go(key, to, GOES, window, cx);
        mover::go(veil, Pose::born(1.0), Go::with(SHEET), window, cx);
        let gone = async move |cx: &mut gpui::AsyncWindowContext| {
            cx.background_executor().timer(WITHDRAWS.mul_f32(slowed())).await;
            let _ = cx.update(|window, cx| {
                mover::forget(key, window, cx);
                mover::forget(veil, window, cx);
                let open = cx.global_mut::<Open>();
                if open.1.as_ref().map(gpui::Entity::entity_id) == Some(palette) {
                    open.1 = None;
                }
                window.refresh();
            });
        };
        window.spawn(cx, gone).detach();
    }
}

/// La feuille `sheet`, montrée sur le bouton `anchor`. PUR.
fn on_the_button(anchor: Option<Bounds<Pixels>>, sheet: Bounds<Pixels>) -> Pose {
    let Some(anchor) = anchor.filter(|_| f32::from(sheet.size.width) > 0.0) else {
        return Pose::born(0.97);
    };
    let to = |at: Pixels, from: Pixels| f32::from(at - from);
    Pose {
        x: to(anchor.center().x, sheet.center().x),
        y: to(anchor.top(), sheet.top()),
        ..Pose::born(anchor.size.width / sheet.size.width)
    }
}

const GOES: Go = Go::with(SHEET).around(0.5, 0.0).glassy();

impl Palette {
    /// Le voile, qui se fond.
    pub(super) fn veiled(&self, veil: impl IntoElement) -> Mover {
        mover(self.emerge.veil(), div().absolute().inset_0().child(veil))
    }

    /// La feuille, qui sort du bouton à sa première mise en place.
    pub(super) fn emerging(&self, sheet: impl IntoElement) -> Div {
        let emerge = self.emerge.clone();
        let (key, veil) = (emerge.0.key, emerge.veil());
        let probe = move |bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App| {
            emerge.0.sheet.set(bounds);
            if emerge.0.fresh.take() {
                mover::leave_from(key, on_the_button(emerge.0.anchor, bounds), GOES, window, cx);
                mover::leave_from(veil, Pose::born(1.0), Go::with(SHEET), window, cx);
            }
        };
        let probe = canvas(probe, |_, _, _, _| {}).absolute().inset_0();
        div()
            .relative()
            .w_full()
            .max_w(gpui::px(760.0))
            .child(mover(key, div().relative().w_full().child(probe).child(sheet)))
    }
}

#[cfg(test)]
mod tests {
    use gpui::{point, px, size};

    use super::*;

    #[test]
    fn it_starts_as_wide_as_its_button_and_where_it_is() {
        let at = |x: f32, y: f32, w: f32, h: f32| Bounds::new(point(px(x), px(y)), size(px(w), px(h)));
        let (button, sheet) = (at(20.0, 120.0, 190.0, 35.0), at(340.0, 81.0, 760.0, 500.0));
        let pose = on_the_button(Some(button), sheet);
        assert_eq!(
            (pose.x, pose.y, pose.scale, pose.opacity),
            (115.0 - 720.0, 39.0, 0.25, 0.0)
        );
        assert_eq!(on_the_button(None, sheet), Pose::born(0.97));
    }
}
