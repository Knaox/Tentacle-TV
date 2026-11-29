//! L'HABIT d'une bande de la fiche (`scroll/EdgeArrows.tsx`) : les flèches de bord au survol, et le
//! branchement de la piste sur son état (`strip.rs`).
use gpui::{AnyElement, App, ClickEvent, Context, Div, SharedString, Stateful, Window, div, prelude::*, px};
use tentacle_gpui_kit::rail::scroll::ScrollSide;
use tentacle_gpui_kit::{Icon, bench, icon, theme};

use super::MediaPage;
use super::strip::{DISC, HOVER_SCALE, Strip, StripFrame, TAP_SCALE};

/// La flèche d'un côté (`EdgeArrows` → `Arrow`, habit sans verre : `bg-glass-tint`, `ring-1
/// ring-line-subtle`, `shadow-elev-2`, liseré de marque au survol).
fn edge_arrow(
    id: SharedString,
    side: ScrollSide,
    reveal: f32,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let p = theme::palette();
    let left = side == ScrollSide::Left;
    let glyph = if left {
        Icon::CaretLeftBold
    } else {
        Icon::CaretRightBold
    };
    let hover = DISC * HOVER_SCALE;
    let tap = DISC * TAP_SCALE;
    let disc = div()
        .id(id.clone())
        .relative()
        .children(bench::probe(id))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(DISC))
        .rounded(theme::RADIUS_PILL)
        .bg(p.glass_tint)
        .border_1()
        .border_color(p.border_subtle)
        .shadow(theme::elev_2())
        .cursor_pointer()
        .hover(move |style| style.size(px(hover)).border_color(gpui::Rgba { a: 0.55, ..p.brand }))
        .active(move |style| style.size(px(tap)))
        .on_click(move |event, window, cx| {
            cx.stop_propagation();
            on_click(event, window, cx);
        })
        .child(icon(glyph, px(16.0), p.text_primary));
    let band = div()
        .absolute()
        .top_0()
        .bottom_0()
        .flex()
        .items_center()
        .opacity(reveal)
        .child(disc);
    if left { band.left(px(4.0)) } else { band.right(px(4.0)) }
}

/// Habille la piste : ses bords fondus là où elle continue, et ses flèches pendant le survol.
/// `on_step` : un pas vers ce côté ; `on_hover` : le pointeur entre ou sort.
pub fn dress(
    id: &str,
    track: impl IntoElement,
    frame: StripFrame,
    on_hover: impl Fn(&bool, &mut Window, &mut App) + 'static,
    on_step: impl Fn(ScrollSide, &mut Window, &mut App) + Clone + 'static,
) -> AnyElement {
    let arrows = frame.reveal > 0.001;
    let arrow = |side: ScrollSide| {
        let on_step = on_step.clone();
        edge_arrow(
            SharedString::from(format!(
                "{id}.{}",
                if side == ScrollSide::Left { "left" } else { "right" }
            )),
            side,
            frame.reveal,
            move |_, window, cx| on_step(side, window, cx),
        )
    };
    div()
        .id(SharedString::from(format!("{id}-strip")))
        .relative()
        .on_hover(on_hover)
        .child(track)
        .when(arrows && frame.more_left, |strip| strip.child(arrow(ScrollSide::Left)))
        .when(arrows && frame.more_right, |strip| {
            strip.child(arrow(ScrollSide::Right))
        })
        .into_any_element()
}

/// Où la fiche garde une de ses bandes : à lire, et à changer.
#[derive(Clone, Copy)]
pub struct Field {
    pub read: fn(&MediaPage) -> &Strip,
    pub write: fn(&mut MediaPage) -> &mut Strip,
}

/// La piste branchée sur sa bande. Elle ne prend que le geste HORIZONTAL (`wheel::HorizontalTrack`,
/// posé par qui la construit) : la molette verticale reste à la page (F-6 — la référence la
/// reprenait de côté, `useHorizontalScroll` ; la page s'arrêtait au milieu d'un défilement).
pub fn track(track: Stateful<Div>, _: Field, _: &mut Context<MediaPage>) -> Stateful<Div> {
    track
}

/// La bande entière de la fiche : sa piste habillée de ses bords et de ses flèches.
pub fn wire(
    id: &str,
    track: impl IntoElement,
    field: Field,
    page: &MediaPage,
    cx: &mut Context<MediaPage>,
) -> AnyElement {
    let frame = (field.read)(page).shown();
    dress(
        id,
        track,
        frame,
        cx.listener(move |page, hovered: &bool, _, cx| {
            if (field.write)(page).set_hovered(*hovered) {
                cx.notify();
            }
        }),
        {
            let entity = cx.entity().downgrade();
            move |side, _, cx| {
                entity
                    .update(cx, |page, cx| {
                        (field.write)(page).step(side);
                        cx.notify();
                    })
                    .ok();
            }
        },
    )
}
