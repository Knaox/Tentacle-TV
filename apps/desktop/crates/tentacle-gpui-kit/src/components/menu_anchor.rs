//! OÙ SE POSE UN MENU : sous son déclencheur (`Dropdown.tsx`), ou à une place de la fenêtre ; par-dessus tout, gardé
//! dans la fenêtre. Tant qu'il est là, la page ne défile plus dessous.
use gpui::{
    Anchor, Anchored, App, Div, ElementId, InteractiveElement, IntoElement, MouseDownEvent, ParentElement, Pixels,
    Point, RenderOnce, Styled, Window, anchored, deferred, div, prelude::FluentBuilder, px,
};

/// Un menu ANCRÉ sous son déclencheur, à 8 points, calé à GAUCHE (`FloatingLayer side="bottom"`) :
/// monté seulement quand il est ouvert, par-dessus tout (`deferred`), gardé dans la fenêtre ; un
/// appui AILLEURS le referme (`on_close`).
pub fn dropdown(
    id: impl Into<ElementId>,
    open: bool,
    trigger: impl IntoElement,
    content: impl IntoElement,
    on_close: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
) -> Div {
    anchored_below(id.into(), open, trigger, content, on_close, false)
}

/// Comme `dropdown`, calé à DROITE de son déclencheur (`align="right"` : le tri).
pub fn dropdown_right(
    id: impl Into<ElementId>,
    open: bool,
    trigger: impl IntoElement,
    content: impl IntoElement,
    on_close: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
) -> Div {
    anchored_below(id.into(), open, trigger, content, on_close, true)
}

/// Le menu se pose sous le déclencheur : une rangée de hauteur nulle le suit dans le flux, et le
/// menu s'ancre à son coin (gauche ou droit). `anchored()` seul se posait au coin du CONTENEUR — par-
/// dessus le déclencheur (vu au banc par `parcourir`, 16/11).
fn anchored_below(
    id: ElementId,
    open: bool,
    trigger: impl IntoElement,
    content: impl IntoElement,
    on_close: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    right: bool,
) -> Div {
    let holder = div().relative().flex().flex_col().child(trigger);
    if !open {
        return holder;
    }
    let list = div()
        .id(id.clone())
        .occlude()
        .mt(px(8.0))
        .on_mouse_down_out(on_close)
        .child(super::surface_scope::surface_scope(content));
    let list = super::opening::Opening::new(id, list, right, false);
    let anchor = over_all(
        anchored()
            .anchor(if right { Anchor::TopRight } else { Anchor::TopLeft })
            .snap_to_window_with_margin(px(8.0))
            .child(list),
    );
    let corner = div()
        .absolute()
        .top_0()
        .map(|corner| if right { corner.right_0() } else { corner.left_0() });
    holder.child(div().relative().w_full().h(px(0.0)).child(corner.child(anchor)))
}

/// Un panneau FLOTTANT posé à une place de la fenêtre : son coin `corner` vient en `position`
/// (coordonnées de la fenêtre), par-dessus tout, gardé dans la fenêtre ; un appui AILLEURS le
/// referme (`on_close`). Pour ce qui s'ancre à un bouton dont on connaît la place (la barre du
/// haut) — sous un déclencheur de la page, `dropdown` suffit.
pub fn floating(
    id: impl Into<ElementId>,
    corner: Anchor,
    position: Point<Pixels>,
    content: impl IntoElement,
    on_close: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let id: ElementId = id.into();
    let panel = div()
        .id(id.clone())
        .occlude()
        .on_mouse_down_out(on_close)
        .child(super::surface_scope::surface_scope(content));
    let right = matches!(corner, Anchor::TopRight | Anchor::BottomRight);
    let bottom = matches!(corner, Anchor::BottomLeft | Anchor::BottomRight);
    let panel = super::opening::Opening::new(id, panel, right, bottom);
    over_all(
        anchored()
            .position(position)
            .anchor(corner)
            .snap_to_window_with_margin(px(8.0))
            .child(panel),
    )
}

/// Par-dessus tout ; et tant qu'il est là, la molette ne fait plus défiler la page, où que soit le pointeur. Les clics,
/// eux, passent : l'appui dehors referme.
fn over_all(menu: Anchored) -> impl IntoElement {
    let still = anchored().position(Point::default()).child(Still);
    deferred(div().absolute().child(still).child(menu)).with_priority(1)
}

/// Toute la fenêtre, qui retient la molette.
#[derive(IntoElement)]
struct Still;

impl RenderOnce for Still {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let size = window.viewport_size();
        div()
            .w(size.width)
            .h(size.height)
            .on_scroll(|_, _, cx| cx.stop_propagation())
    }
}
