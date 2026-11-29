//! Le PANNEAU d'une pastille de la barre d'outils — `FilterMenu` (`FloatingLayer side="bottom"`) :
//! 8 points SOUS la pastille, calé sur son bord gauche (ou droit, `align="right"`), par-dessus
//! tout. Le cadre de la pastille est relevé à chaque image ; le panneau est le `floating` du kit.
//! (Le `dropdown` du kit s'ancrait SUR son déclencheur : `besoins/socle.md`.)
//!
//! Et `CheckRow` : la ligne cochable des menus — une case pour ce qui se cumule (genres,
//! plateformes), une coche d'accent à gauche pour un choix unique (le tri).
use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    Anchor, App, Bounds, ClickEvent, Div, ElementId, IntoElement, MouseDownEvent, Pixels, SharedString, Window, canvas,
    div, point, prelude::*, px,
};
use tentacle_gpui_kit::components::{check, floating};
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{Icon, bench, icon};

/// L'écart entre la pastille et son panneau.
const GAP: f32 = 8.0;

/// La pastille, et son panneau quand il est ouvert.
pub fn anchored_menu(
    id: impl Into<ElementId>,
    open: bool,
    trigger: impl IntoElement,
    content: impl IntoElement,
    on_close: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    frame: Rc<Cell<Bounds<Pixels>>>,
    right: bool,
) -> Div {
    let place = frame.get();
    // Posé SUR la pastille (`top_0`, `left_0`) : sans eux, l'absolu prend sa place d'après elle.
    let measure = canvas(move |bounds, _, _| frame.set(bounds), |_, _, _, _| {})
        .absolute()
        .top_0()
        .left_0()
        .size_full();
    let holder = div().relative().flex_none().child(trigger).child(measure);
    if !open {
        return holder;
    }
    let (corner, x) = if right {
        (Anchor::TopRight, place.right())
    } else {
        (Anchor::TopLeft, place.left())
    };
    let top = place.bottom() + px(GAP);
    holder.child(floating(id, corner, point(x, top), content, on_close))
}

/// La marque d'une ligne cochable.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    /// `mark="box"` : une case (`.ui-check`).
    Box,
    /// `mark="check"` : une coche à l'accent, seule, dans 16 points.
    Check,
}

/// `CheckRow` (`.ui-menu-item`) : la marque, puis le libellé coupé d'une ellipse.
pub fn check_row(
    id: SharedString,
    label: String,
    mark: Mark,
    checked: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let p = theme::palette();
    let ink = if checked { p.text_primary } else { p.text_secondary };
    let marker = match mark {
        Mark::Box => check(checked).into_any_element(),
        Mark::Check => div()
            .w(px(16.0))
            .flex_none()
            .flex()
            .justify_center()
            .children(checked.then(|| icon(Icon::CheckBold, px(15.0), p.accent)))
            .into_any_element(),
    };
    // `title={label}` (H-6) : un libellé long (un genre importé, une plateforme) se lit en entier au survol.
    div()
        .id(id.clone())
        .tooltip(tentacle_gpui_kit::components::tip(label.clone()))
        .children(bench::probe(id))
        .w_full()
        .min_h(px(36.0))
        .px(px(10.0))
        .py(px(6.0))
        .flex()
        .items_center()
        .gap(px(10.0))
        .rounded(theme::RADIUS_MD)
        .text_size(px(14.0))
        .text_color(ink)
        .cursor_pointer()
        .hover(move |style| style.bg(p.fill_soft).text_color(p.text_primary))
        .on_click(on_click)
        .child(marker)
        .child(div().flex_1().min_w_0().truncate().child(label))
}
