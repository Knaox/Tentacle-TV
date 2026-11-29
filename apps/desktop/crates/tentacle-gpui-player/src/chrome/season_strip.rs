//! La BANDE DES SAISONS du panneau « Épisodes » (`SeasonTabs.tsx`) et ce qui l'amène où il faut
//! (H-25) : la saison affichée ramenée au centre si elle sort de la partie nette de la bande
//! (`reveal`, fondus de 64 px exclus), l'épisode en cours centré dans la liste à l'ouverture
//! (`scrollIntoView({ block: "center" })`), et les flèches de bord au survol (`EdgeArrows`,
//! `look="glyph"` : le chevron blanc seul), du côté qui déborde, d'un pas de 85 % de la bande.
use gpui::{
    AnyElement, App, Bounds, Div, InteractiveElement, IntoElement, ParentElement, Pixels, Point, Rgba, ScrollHandle,
    Stateful, StatefulInteractiveElement, Styled, Window, div, point, px,
};
use tentacle_gpui_kit::wheel::HorizontalTrack;
use tentacle_gpui_kit::{Icon, bench, icon, motion, theme};

/// La largeur d'un fondu de bord : une pastille qui s'y trouve n'est pas « visible » (`EDGE`).
const EDGE: f32 = 64.0;
/// Le pas d'une flèche : 85 % de la bande (`useHorizontalScroll`).
const STEP: f32 = 0.85;
/// Une bande déborde au-delà de ceci (`EDGE_EPSILON`).
const EPSILON: f32 = 4.0;

/// Une couche d'onglet (`::before`, `::after`) : sous le libellé, à son opacité.
pub fn tab_layer(color: Rgba, opacity: f32) -> Div {
    div()
        .absolute()
        .inset_0()
        .rounded(theme::RADIUS_PILL)
        .bg(color)
        .opacity(opacity)
}

/// La couche de la saison affichée : verre allumé, le DÉGRADÉ de marque rose-violet (H-25, choix
/// de Damien : CEF y met l'accent uni) ; sinon la pastille ivoire du ton sombre (`seasonTabs.css`).
pub fn selected_layer(glass: bool, ivory: Rgba, opacity: f32) -> Div {
    if glass {
        div()
            .absolute()
            .inset_0()
            .rounded(theme::RADIUS_PILL)
            .bg(theme::cta_brand_gradient())
            .opacity(opacity)
    } else {
        tab_layer(ivory, opacity)
    }
}

/// La bande (`px-2 pb-2`, 8 px entre deux onglets) : elle défile de côté, suivie par `handle`.
pub fn strip(id: &'static str, handle: &ScrollHandle) -> Stateful<Div> {
    div()
        .id(id)
        .flex_none()
        .px(px(8.0))
        .pb(px(8.0))
        .flex()
        .gap(px(8.0))
        .horizontal_track()
        .track_scroll(handle)
}

/// Le décalage qui CENTRE un élément sur l'axe (`horizontal` : x, sinon y), borné à la course
/// (`max` : le défilement possible, positif ; un décalage GPUI est négatif). `edge` : s'il est déjà
/// entier hors des fondus, `None` (rien à bouger). `item` : son cadre à l'écran, décalage compris.
pub fn centred(
    container: Bounds<Pixels>,
    item: Bounds<Pixels>,
    offset: Point<Pixels>,
    max: Point<Pixels>,
    horizontal: bool,
    edge: f32,
) -> Option<Point<Pixels>> {
    let pick = |p: Point<Pixels>| f32::from(if horizontal { p.x } else { p.y });
    let (view, size) = if horizontal {
        (f32::from(container.size.width), f32::from(item.size.width))
    } else {
        (f32::from(container.size.height), f32::from(item.size.height))
    };
    // La place de l'élément dans le contenu (sans le défilement).
    let start = pick(item.origin) - pick(container.origin) - pick(offset);
    let scrolled = -pick(offset);
    if start >= scrolled + edge && start + size <= scrolled + view - edge {
        return None;
    }
    let target = (start - (view - size) / 2.0).clamp(0.0, pick(max).max(0.0));
    Some(if horizontal {
        point(px(-target), offset.y)
    } else {
        point(offset.x, px(-target))
    })
}

/// Fait apparaître l'élément `ix` de `handle` (centré) ; `false` tant que sa place n'est pas connue.
pub fn reveal(handle: &ScrollHandle, ix: usize, horizontal: bool) -> bool {
    let Some(item) = handle.bounds_for_item(ix) else {
        return false;
    };
    let edge = if horizontal { EDGE } else { 0.0 };
    if let Some(offset) = centred(
        handle.bounds(),
        item,
        handle.offset(),
        handle.max_offset(),
        horizontal,
        edge,
    ) {
        handle.set_offset(offset);
    }
    true
}

/// Les flèches de bord d'une bande survolée (`level` : l'avancée de son fondu, 150 ms).
pub fn arrows(handle: &ScrollHandle, level: f32, window: &mut Window, cx: &mut App) -> Vec<AnyElement> {
    if level <= 0.001 {
        return Vec::new();
    }
    let (scrolled, max) = (-f32::from(handle.offset().x), f32::from(handle.max_offset().x));
    let mut out = Vec::new();
    if scrolled > EPSILON {
        out.push(arrow(handle, true, level, window, cx));
    }
    if scrolled < max - EPSILON {
        out.push(arrow(handle, false, level, window, cx));
    }
    out
}

/// Une flèche (`.lgp-btn--small.lgp-edge-arrow`) : le chevron blanc de 16 px, sans surface, qui
/// grandit de 15 % au survol ; à 4 px du bord (`left-1`, `right-1`).
fn arrow(handle: &ScrollHandle, left: bool, level: f32, window: &mut Window, cx: &mut App) -> AnyElement {
    let id = if left {
        "player-seasons-left"
    } else {
        "player-seasons-right"
    };
    let (hover, track) = motion::hover(
        gpui::SharedString::from(format!("{id}.hover")),
        (theme::DURATION_HOVER, theme::DURATION_HOVER),
        theme::ease_css(),
        window,
        cx,
    );
    let handle = handle.clone();
    let glyph = if left { Icon::CaretLeft } else { Icon::CaretRight };
    let button = div()
        .id(id)
        .relative()
        .size(px(28.0))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .children(bench::probe(id))
        .on_hover(track)
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            let width = f32::from(handle.bounds().size.width) * STEP;
            let max = f32::from(handle.max_offset().x);
            let at = -f32::from(handle.offset().x) + if left { -width } else { width };
            handle.set_offset(point(px(-at.clamp(0.0, max.max(0.0))), handle.offset().y));
            window.refresh();
        })
        .child(icon(glyph, px(16.0 * (1.0 + 0.15 * hover)), theme::hex(0xFFFFFF)));
    let side = div()
        .absolute()
        .top_0()
        .bottom(px(8.0))
        .flex()
        .items_center()
        .opacity(level)
        .child(button);
    if left { side.left(px(4.0)) } else { side.right(px(4.0)) }.into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Bounds, size};

    fn rect(x: f32, y: f32, w: f32, h: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(x), px(y)), size(px(w), px(h)))
    }

    #[test]
    fn a_tab_past_the_right_edge_is_centred() {
        // Bande de 400 à x = 100, la saison 5 à 380 px du début du contenu, 90 de large.
        let item = rect(100.0 + 380.0, 0.0, 90.0, 34.0);
        let offset = centred(
            rect(100.0, 0.0, 400.0, 34.0),
            item,
            point(px(0.0), px(0.0)),
            point(px(300.0), px(0.0)),
            true,
            64.0,
        );
        assert_eq!(offset, Some(point(px(-225.0), px(0.0))));
    }

    #[test]
    fn a_visible_tab_does_not_move() {
        let item = rect(100.0 + 120.0, 0.0, 90.0, 34.0);
        assert_eq!(
            centred(
                rect(100.0, 0.0, 400.0, 34.0),
                item,
                point(px(0.0), px(0.0)),
                point(px(300.0), px(0.0)),
                true,
                64.0
            ),
            None
        );
    }

    #[test]
    fn the_current_episode_is_centred_and_bounded() {
        // Liste de 300 de haut, l'épisode 12 à 900 px dans le contenu : centré à 900 − 120.
        let list = rect(0.0, 50.0, 416.0, 300.0);
        let item = rect(0.0, 50.0 + 900.0, 416.0, 60.0);
        let offset = centred(
            list,
            item,
            point(px(0.0), px(0.0)),
            point(px(0.0), px(2000.0)),
            false,
            0.0,
        );
        assert_eq!(offset, Some(point(px(0.0), px(-780.0))));
        // En fin de liste : la course s'arrête au bout.
        let offset = centred(
            list,
            item,
            point(px(0.0), px(0.0)),
            point(px(0.0), px(700.0)),
            false,
            0.0,
        );
        assert_eq!(offset, Some(point(px(0.0), px(-700.0))));
    }
}
