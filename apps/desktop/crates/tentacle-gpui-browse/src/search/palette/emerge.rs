//! LA PALETTE SORT DE SON BOUTON, et y rentre : « Rechercher », dans la colonne, devient la feuille. Sans bouton à
//! l'écran (une page qui l'ouvre avec sa saisie), elle paraît sur place.
//!
//! Le champ écoute dès l'image de l'appui : elle ne fait jamais attendre une frappe. Fermée, elle a déjà rendu le
//! clavier et la souris à la page ; ce qu'on voit rentrer n'est plus qu'une image.
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gpui::{App, Bounds, Context, Div, EntityId, IntoElement, Pixels, Task, Window, canvas, div, prelude::*};
use tentacle_gpui_kit::motion::mover::{self, Go, Mover, Pose, mover};
use tentacle_gpui_kit::motion::spring::{SHEET, slowed};

use super::{Open, Palette};

/// Le temps qu'elle met à rentrer, avant de ne plus être dessinée.
const WITHDRAWS: Duration = Duration::from_millis(260);

pub(super) struct Emerge {
    anchor: Option<Bounds<Pixels>>,
    key: u64,
    /// Elle n'a pas encore été posée : la première mise en place dit d'où elle part.
    fresh: Rc<Cell<bool>>,
    /// Sa place, posée.
    sheet: Rc<Cell<Bounds<Pixels>>>,
    pub leaving: bool,
    gone: Option<Task<()>>,
}

impl Emerge {
    pub fn from(anchor: Option<Bounds<Pixels>>, palette: EntityId) -> Self {
        Self {
            anchor,
            key: mover::key(("palette", palette)),
            fresh: Rc::new(Cell::new(true)),
            sheet: Rc::default(),
            leaving: false,
            gone: None,
        }
    }

    fn veil(&self) -> u64 {
        mover::key((self.key, "veil"))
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
    /// Elle rentre dans son bouton, puis s'en va.
    pub(super) fn withdraw(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let emerge = &mut self.emerge;
        emerge.leaving = true;
        let to = on_the_button(emerge.anchor, emerge.sheet.get());
        let (key, veil) = (emerge.key, emerge.veil());
        mover::go(key, to, GOES, window, cx);
        mover::go(veil, Pose::born(1.0), Go::with(SHEET), window, cx);
        emerge.gone = Some(cx.spawn_in(window, async move |palette, cx| {
            cx.background_executor().timer(WITHDRAWS.mul_f32(slowed())).await;
            let _ = cx.update(|window, cx| {
                mover::forget(key, window, cx);
                mover::forget(veil, window, cx);
                let open = cx.global_mut::<Open>();
                if open.1.as_ref().map(gpui::Entity::entity_id) == Some(palette.entity_id()) {
                    open.1 = None;
                }
                window.refresh();
            });
        }));
    }

    /// Le voile, qui se fond.
    pub(super) fn veiled(&self, veil: impl IntoElement) -> Mover {
        mover(self.emerge.veil(), div().absolute().inset_0().child(veil))
    }

    /// La feuille, qui sort du bouton à sa première mise en place.
    pub(super) fn emerging(&self, sheet: impl IntoElement) -> Div {
        let emerge = &self.emerge;
        let (key, veil, anchor) = (emerge.key, emerge.veil(), emerge.anchor);
        let (fresh, place) = (emerge.fresh.clone(), emerge.sheet.clone());
        let probe = move |bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App| {
            place.set(bounds);
            if fresh.take() {
                mover::leave_from(key, on_the_button(anchor, bounds), GOES, window, cx);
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
