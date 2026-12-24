//! LES LIGNES D'UN MENU, d'une liste, dans une hauteur que la fenêtre borne. Plus longues, elles défilent à la molette
//! et leur pouce le dit ; la page dessous ne bouge pas (la couche du menu retient la souris). Tout `menu()` l'a
//! d'office : aucun écran n'a à compter ses lignes. Une liste sous un champ de recherche : `scroll_rows`.
use std::cell::RefCell;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, Entity, FocusHandle, IntoElement, Pixels, RenderOnce, ScrollHandle, SharedString,
    WeakFocusHandle, Window, canvas, div, point, prelude::*, px,
};

use super::scroll_thumb::scroll_thumb;

/// Un menu, au plus haut : au-delà, l'œil se perd, et le menu couvre toute la page.
const TALLEST: f32 = 520.0;
/// La marge d'un menu.
pub(super) const PAD: f32 = 8.0;
/// Ce qui reste autour : l'air des deux bords de la fenêtre, et les marges du menu.
const AROUND: f32 = 16.0 + 16.0;

/// La hauteur au plus des lignes dans une fenêtre de `window` points. PUR.
fn room(window: f32) -> f32 {
    (window - AROUND).max(0.0)
}

/// Le défilement à donner pour que `(haut, bas)` tienne dans `view`, à `offset` maintenant (négatif vers le bas). PUR.
fn shown_at((top, bottom): (f32, f32), view: (f32, f32), offset: f32) -> f32 {
    if top < view.0 {
        offset + view.0 - top
    } else if bottom > view.1 {
        offset + view.1 - bottom
    } else {
        offset
    }
}

/// Une liste qui défile, et la ligne au clavier qu'elle a montrée en dernier.
#[derive(Clone, Default)]
struct Held {
    scroll: ScrollHandle,
    aimed: Rc<RefCell<Option<WeakFocusHandle>>>,
}

thread_local! {
    /// La liste qu'on dessine : ses lignes la retrouvent.
    static CURRENT: RefCell<Option<Held>> = const { RefCell::new(None) };
}

/// `rows`, l'une sous l'autre, dans `tallest` points au plus (et jamais plus que la fenêtre).
pub fn scroll_rows(
    id: impl Into<SharedString>,
    tallest: f32,
    rows: impl IntoIterator<Item = impl IntoElement>,
) -> ScrollRows {
    ScrollRows {
        id: id.into(),
        tallest,
        rows: rows.into_iter().map(IntoElement::into_any_element).collect(),
        slack: 0.0,
        thumb: -6.0,
    }
}

/// Le contenu d'un `menu()`, étendu à ses marges : le pouce y tient, le sien ou celui d'une liste qu'il porte.
pub(crate) fn of_menu(rows: Vec<AnyElement>) -> ScrollRows {
    ScrollRows {
        slack: PAD,
        thumb: 2.0,
        ..scroll_rows("menu-rows", TALLEST, rows)
    }
}

#[derive(IntoElement)]
pub struct ScrollRows {
    id: SharedString,
    tallest: f32,
    rows: Vec<AnyElement>,
    /// De combien ce qui défile déborde de chaque côté, sans décaler les lignes.
    slack: f32,
    /// Où est le pouce, depuis le bord droit : d'office dans la marge du menu, où il ne passe sur aucune ligne.
    thumb: f32,
}

impl ScrollRows {
    /// Une surface sans marge à elle : le pouce se pose sur le bord du contenu.
    pub fn flush(mut self) -> Self {
        self.thumb = 3.0;
        self
    }
}

impl RenderOnce for ScrollRows {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let held: Entity<Held> = window.use_keyed_state(self.id.clone(), cx, |_, _| Held::default());
        let held = held.read(cx).clone();
        let scroll = held.scroll.clone();
        CURRENT.set(Some(held));
        // Mesurée à sa première image : le pouce paraît à la suivante.
        if f32::from(scroll.bounds().size.height) <= 0.0 {
            window.request_animation_frame();
        }
        let tallest = room(f32::from(window.viewport_size().height)).min(self.tallest);
        div()
            .relative()
            .when(self.slack == 0.0, |rows| rows.w_full())
            .mx(px(-self.slack))
            .min_h_0()
            .flex()
            .flex_col()
            .child(
                div()
                    .id(self.id)
                    .w_full()
                    .px(px(self.slack))
                    .max_h(px(tallest))
                    .overflow_y_scroll()
                    .track_scroll(&scroll)
                    // Dans un bloc à elles : bornées par la fenêtre, les lignes défilent, elles ne se tassent pas.
                    .child(div().w_full().flex().flex_col().children(self.rows)),
            )
            .children(scroll_thumb(&scroll).map(|thumb| thumb.right(px(self.thumb)).w(px(4.0))))
    }
}

/// À poser dans une ligne que le clavier vise : elle vient à l'écran, une fois.
pub(super) fn follow(focus: &FocusHandle) -> impl IntoElement {
    let focus = focus.downgrade();
    let show = move |bounds: Bounds<Pixels>, window: &mut Window, _: &mut App| {
        let Some(held) = CURRENT.with_borrow(Clone::clone) else {
            return;
        };
        let view = held.scroll.bounds();
        if view.size.height <= px(0.0) || held.aimed.borrow().as_ref() == Some(&focus) {
            return;
        }
        held.aimed.replace(Some(focus));
        let ends = |bounds: Bounds<Pixels>| (f32::from(bounds.top()), f32::from(bounds.bottom()));
        let offset = held.scroll.offset();
        let to = shown_at(ends(bounds), ends(view), f32::from(offset.y));
        if to != f32::from(offset.y) {
            held.scroll.set_offset(point(offset.x, px(to)));
            window.request_animation_frame();
        }
    };
    canvas(show, |_, _, _, _| {}).absolute().inset_0()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_menu_never_goes_past_the_window() {
        assert_eq!(room(500.0), 468.0);
        assert_eq!(room(1400.0), 1368.0);
        assert_eq!(room(10.0), 0.0);
    }

    #[test]
    fn the_row_under_the_keyboard_comes_into_view() {
        let view = (100.0, 300.0);
        assert_eq!(shown_at((150.0, 188.0), view, -40.0), -40.0);
        assert_eq!(shown_at((290.0, 328.0), view, -40.0), -68.0);
        assert_eq!(shown_at((70.0, 108.0), view, -40.0), -10.0);
    }
}
