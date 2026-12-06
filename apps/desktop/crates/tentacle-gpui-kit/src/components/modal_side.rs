//! La FEUILLE LATÉRALE de la modale (`Sheet.tsx`, `.lg-sheet`) : toute la hauteur, à droite.
use gpui::{Animation, AnimationExt, AnyElement, AnyView, FocusHandle, ParentElement, Styled, div, prelude::*, px};

use super::{Primary, SIDE_GLASS_RADIUS, veil};
use crate::glass::GlassSpec;
use crate::{motion, theme};

/// La feuille latérale (`Sheet.tsx`, `side="right"`). Verre allumé : le verre des feuilles
/// (`.lg-sheet[data-side]`, rayon 28 à gauche seulement) — le verre natif arrondit ses quatre coins,
/// la feuille déborde donc de son rayon hors de la fenêtre, à droite (ses coins collés au bord).
pub(super) fn side_sheet(
    view: AnyView,
    width: f32,
    serial: usize,
    focus: FocusHandle,
    primary: Option<Primary>,
) -> AnyElement {
    let p = theme::palette();
    let bleed = if crate::glass::enabled() {
        SIDE_GLASS_RADIUS
    } else {
        0.0
    };
    let panel = crate::glass::surface(("side-sheet", serial), GlassSpec::surface().radius(SIDE_GLASS_RADIUS))
        .occlude()
        .absolute()
        .top_0()
        .bottom_0()
        .right(px(-bleed))
        .w(px(width + bleed))
        .pr(px(bleed))
        .max_w_full()
        .bg(p.surface_sheet)
        .rounded_tl(theme::RADIUS_3XL)
        .rounded_bl(theme::RADIUS_3XL)
        .shadow(theme::shadow_sheet())
        .text_color(p.text_primary)
        .overflow_hidden()
        .child(
            div()
                .id(("side-sheet-body", serial))
                .size_full()
                .overflow_y_scroll()
                .child(view),
        );
    let panel = panel.with_animation(
        ("side-sheet-in", serial),
        Animation::new(theme::DURATION_SHEET_IN).with_easing(theme::ease_drawer()),
        move |panel, t| panel.right(px(-width * (1.0 - t) - bleed)),
    );
    let shade = veil(("side-sheet-scrim", serial), &focus, primary)
        .bg(gpui::Rgba {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 0.55,
        })
        .child(panel);
    motion::fade_in(("side-sheet-veil", serial), shade, theme::DURATION_SHEET_OUT).into_any_element()
}
