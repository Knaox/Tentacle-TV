//! Les PIÈCES d'une rangée : son en-tête (`RowHeader`), ses flèches (`RowScrollControls`), son
//! squelette d'attente.
use gpui::{
    App, ClickEvent, Div, SharedString, Stateful, Window, div, linear_color_stop, linear_gradient, prelude::*, px,
};

use super::scroll::ScrollSide;
use crate::cards::CardShape;
use crate::cards::sizes::{self, CardSize, ROW_GAP};
use crate::components::skeleton;
use crate::theme::{self, TextScaleExt, WEIGHT_SEMIBOLD};
use crate::{Icon, i18n, icon, route};

/// Le survol de « Tout voir » : `background-color` et `color` en 160 ms, `ease` (relevé de la
/// référence) ; `None` (un appelant sans fenêtre) : le survol sans transition.
type SeeAllHover = Option<(f32, crate::motion::HoverTrack)>;

/// « Tout voir » (`a.btn.btn-sm.btn-ghost`) : un lien discret, son chevron à droite.
fn see_all_link(id: &str, path: String, hover: SeeAllHover) -> Stateful<Div> {
    let p = theme::palette();
    let name = SharedString::from(format!("rail.{id}.seeAll"));
    let link = div()
        .id(name.clone())
        .group("see-all")
        .relative()
        .children(crate::bench::probe(name))
        .ml_auto()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(6.0))
        .h(px(32.0))
        .px(px(13.0))
        .rounded(theme::RADIUS_PILL)
        .text_size(px(13.0))
        .line_height(px(13.0))
        .font_weight(WEIGHT_SEMIBOLD)
        .cursor_pointer()
        .on_click(move |_, _, cx| route::navigate(path.as_str(), cx))
        .child(i18n::tr("common:seeAll"));
    match hover {
        Some((level, track)) => {
            let clear = gpui::Rgba { a: 0.0, ..p.fill_soft };
            let ink = crate::motion::mix_rgba(p.text_secondary, p.text_primary, level);
            link.bg(crate::motion::mix_rgba(clear, p.fill_soft, level))
                .text_color(ink)
                .on_hover(move |hovered, window, cx| track(hovered, window, cx))
                .child(icon(Icon::CaretRightBold, px(12.0), ink))
        }
        None => link
            .text_color(p.text_secondary)
            .hover(|style| style.bg(p.fill_soft).text_color(p.text_primary))
            .child(
                icon(Icon::CaretRightBold, px(12.0), p.text_secondary)
                    .group_hover("see-all", |style| style.text_color(p.text_primary)),
            ),
    }
}

/// L'en-tête d'une rangée : son titre (`text-heading-2`), et « Tout voir » poussé à droite.
pub fn row_header(id: &str, title: SharedString, see_all: Option<String>) -> Div {
    header(id, title, None, see_all.map(|path| (path, None)))
}

/// `row_header`, son « Tout voir » en transition au survol (le rail).
pub fn row_header_animated(
    id: &str,
    title: SharedString,
    subtitle: Option<SharedString>,
    see_all: Option<String>,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let see_all = see_all.map(|path| {
        let hover = crate::motion::hover(
            SharedString::from(format!("rail.{id}.seeAll.hover")),
            (theme::DURATION_HOVER, theme::DURATION_HOVER),
            theme::ease_css(),
            window,
            cx,
        );
        (path, Some(hover))
    });
    header(id, title, subtitle, see_all)
}

/// `subtitle` : la phrase qui suit le titre (`text-[13px] text-content-tertiary`, `gap-3` — le « Là où vous
/// vous êtes arrêté » de l'étagère « Reprendre » de Ma liste).
fn header(
    id: &str,
    title: SharedString,
    subtitle: Option<SharedString>,
    see_all: Option<(String, SeeAllHover)>,
) -> Div {
    let p = theme::palette();
    div()
        .flex()
        .items_center()
        .gap(px(10.0))
        // Sa hauteur est celle de son contenu : 24 (le titre seul), 32 avec « Tout voir ».
        .mb(px(4.0))
        .px(theme::ROW_GUTTER_DESKTOP)
        .child(
            div()
                .text_scale(theme::HEADING_2)
                .text_color(p.text_primary)
                .truncate()
                .child(title),
        )
        .children(subtitle.map(|subtitle| {
            div()
                .ml(px(2.0))
                .flex_none()
                .text_size(px(13.0))
                .text_color(p.text_tertiary)
                .child(subtitle)
        }))
        .children(see_all.map(|(path, hover)| see_all_link(id, path, hover)))
}

/// Une flèche de rangée : sa bande dégradée sur le bord (`w-16`, du haut à 48 px du bas), et son
/// disque de 40 (`bg-surface-4`, `shadow-elev-2`). `fade` : l'avancée de son fondu.
/// Les deux premiers arrêts du fondu d'un bord de rangée (`--row-fade-*`) : au bord, puis à 45 %.
pub fn fade_stops(glass: bool) -> (f32, f32) {
    if glass { (0.38, 0.14) } else { (0.92, 0.55) }
}

pub fn row_arrow(
    id: SharedString,
    side: ScrollSide,
    fade: f32,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let p = theme::palette();
    // Le disque au survol : `surface-4` → `surface-3` en 160 ms (`transition-colors`).
    let (level, track) = crate::motion::hover(
        SharedString::from(format!("{id}.hover")),
        (theme::DURATION_HOVER, theme::DURATION_HOVER),
        theme::ease_css(),
        window,
        cx,
    );
    // `linear-gradient(90deg, rgba(surface-0, .92) 0%, rgba(surface-0, .55) 45%, transparent 100%)` :
    // la page elle-même (sombre ou claire) qui recouvre le bord — trois arrêts, donc deux calques.
    let page = p.surface_0;
    let ink = |alpha: f32| gpui::Rgba { a: alpha, ..page };
    // Verre allumé, le bord s'allège (`:root[data-liquid-glass="native"]`, 0,38 → 0,14 → 0) : sous
    // le voile d'avant, le fond d'ambiance rose devenait une bavure noire autour de la flèche (F-25).
    let (edge, middle) = fade_stops(crate::glass::enabled());
    let left = side == ScrollSide::Left;
    let (angle, glyph) = if left {
        (90.0, Icon::CaretLeft)
    } else {
        (270.0, Icon::CaretRight)
    };
    let near = div()
        .absolute()
        .top_0()
        .bottom_0()
        .w(gpui::relative(0.45))
        .bg(linear_gradient(
            angle,
            linear_color_stop(ink(edge), 0.0),
            linear_color_stop(ink(middle), 1.0),
        ));
    let far = div()
        .absolute()
        .top_0()
        .bottom_0()
        .w(gpui::relative(0.55))
        .bg(linear_gradient(
            angle,
            linear_color_stop(ink(middle), 0.0),
            linear_color_stop(ink(0.0), 1.0),
        ));
    let (near, far) = if left {
        (near.left_0(), far.right_0())
    } else {
        (near.right_0(), far.left_0())
    };
    let mark = crate::bench::probe(id.clone());
    let button = div()
        .id(id)
        .relative()
        .children(mark)
        .flex()
        .items_center()
        .justify_center()
        .size(px(40.0))
        .rounded(theme::RADIUS_PILL)
        .bg(crate::motion::mix_rgba(p.surface_4, p.surface_3, level))
        .shadow(theme::elev_2())
        .cursor_pointer()
        .on_hover(move |hovered, window, cx| track(hovered, window, cx))
        .on_click(move |event, window, cx| {
            cx.stop_propagation();
            on_click(event, window, cx);
        })
        .child(icon(glyph, px(20.0), p.text_primary));
    let band = div()
        .absolute()
        .top_0()
        .bottom(px(48.0))
        .w(px(64.0))
        .flex()
        .items_center()
        .justify_center()
        .opacity(fade)
        .child(near)
        .child(far)
        .child(button);
    if left { band.left_0() } else { band.right_0() }
}

/// Le squelette d'une rangée en attente, à la FORME de la rangée : son titre, puis ses cartes.
pub fn row_skeleton(id: &str, shape: CardShape, size: CardSize, viewport: f32) -> Div {
    let gutter = f32::from(theme::ROW_GUTTER_DESKTOP);
    let (widths, vw, ratio) = match shape {
        CardShape::Poster => (sizes::poster_widths(size), sizes::POSTER_VW, 1.5),
        CardShape::Landscape => (sizes::episode_widths(size), sizes::EPISODE_VW, 9.0 / 16.0),
    };
    let width = sizes::fitted_width(widths, vw, viewport, gutter);
    let count = ((viewport - gutter) / (width + ROW_GAP)).ceil().max(1.0) as usize;
    let name = |part: &str, index: usize| SharedString::from(format!("rail-skeleton-{id}-{part}-{index}"));
    div()
        .w_full()
        .mb(px(40.0))
        .overflow_hidden()
        .child(
            div()
                .flex()
                .items_center()
                .h(px(24.0))
                .mb(px(4.0))
                .px(theme::ROW_GUTTER_DESKTOP)
                .child(skeleton(name("title", 0), px(220.0), px(20.0), theme::RADIUS_SM)),
        )
        .child(
            div()
                .flex()
                .gap(px(ROW_GAP))
                .pt(px(32.0))
                .pb(px(24.0))
                .px(theme::ROW_GUTTER_DESKTOP)
                .children((0..count).map(|index| {
                    div()
                        .flex_none()
                        .flex()
                        .flex_col()
                        .child(skeleton(
                            name("card", index),
                            px(width),
                            px(width * ratio),
                            theme::RADIUS_LG,
                        ))
                        .child(div().h(px(48.0)))
                })),
        )
}
