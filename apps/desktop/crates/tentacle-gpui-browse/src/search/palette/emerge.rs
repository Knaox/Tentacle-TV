//! LA PALETTE PARAÎT sur place, en un fondu, et s'efface de même : on l'ouvre au clavier, dix fois par heure.
//!
//! Le champ écoute dès l'image de l'appui : elle ne fait jamais attendre une frappe. Fermée, elle a déjà rendu le
//! clavier et la souris à la page ; ce qu'on voit s'effacer n'est plus qu'une image.
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gpui::{App, Div, EntityId, IntoElement, Window, canvas, div, prelude::*};
use tentacle_gpui_kit::motion::mover::{self, Go, Mover, Pose, mover};
use tentacle_gpui_kit::motion::spring::{SHEET, slowed};

use super::{Open, Palette};

/// Le temps qu'elle met à s'effacer, avant de ne plus être dessinée.
const WITHDRAWS: Duration = Duration::from_millis(260);

/// Partagé entre la palette et ce qui la tient : elle se ferme souvent depuis l'un de ses propres gestes, où l'on ne peut
/// pas la retoucher.
#[derive(Clone)]
pub(super) struct Emerge(Rc<Emerging>);

struct Emerging {
    palette: EntityId,
    key: u64,
    /// Elle n'a pas encore été posée : sa première mise en place la fait paraître.
    fresh: Cell<bool>,
    leaving: Cell<bool>,
}

impl Emerge {
    pub fn new(palette: EntityId) -> Self {
        Self(Rc::new(Emerging {
            palette,
            key: mover::key(("palette", palette)),
            fresh: Cell::new(true),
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

    /// Elle s'efface, puis s'en va.
    pub fn withdraw(&self, window: &mut Window, cx: &mut App) {
        self.0.leaving.set(true);
        let (key, veil, palette) = (self.0.key, self.veil(), self.0.palette);
        mover::go(key, Pose::born(1.0), GOES, window, cx);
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

const GOES: Go = Go::with(SHEET).glassy();

impl Palette {
    /// Le voile, qui se fond.
    pub(super) fn veiled(&self, veil: impl IntoElement) -> Mover {
        mover(self.emerge.veil(), div().absolute().inset_0().child(veil))
    }

    /// La feuille, qui paraît à sa première mise en place.
    pub(super) fn emerging(&self, sheet: impl IntoElement) -> Div {
        let emerge = self.emerge.clone();
        let (key, veil) = (emerge.0.key, emerge.veil());
        let probe = move |_: gpui::Bounds<gpui::Pixels>, window: &mut Window, cx: &mut App| {
            if emerge.0.fresh.take() {
                mover::leave_from(key, Pose::born(1.0), GOES, window, cx);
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
