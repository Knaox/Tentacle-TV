//! Les PIÈCES d'une rangée : son en-tête (`RowHeader`), ses flèches (`RowScrollControls`), son
//! squelette d'attente.
use gpui::{
    App, ClickEvent, Div, SharedString, Stateful, Window, div, linear_color_stop, linear_gradient, prelude::*, px,
};

use super::scroll::ScrollSide;
use crate::cards::CardShape;
use crate::cards::sizes::{self, CardSize, ROW_GAP};
use crate::components::skeleton;
use crate::theme::{self, TextScaleExt, TitleSize, WEIGHT_SEMIBOLD};
use crate::{Icon, i18n, icon, route};

/// « Tout voir » : des mots, à droite, qui prennent la couleur vive sous le pointeur.
fn see_all_link(id: &str, path: String) -> Stateful<Div> {
    let p = theme::palette();
    let name = SharedString::from(format!("rail.{id}.seeAll"));
    div()
        .id(name.clone())
        .relative()
        .children(crate::bench::probe(name))
        .ml_auto()
        .flex_none()
        .text_size(px(14.0))
        .line_height(px(22.0))
        .font_weight(WEIGHT_SEMIBOLD)
        .text_color(p.text_secondary)
        .hover(|style| style.text_color(p.accent))
        .cursor_pointer()
        .on_click(move |_, _, cx| route::navigate(path.as_str(), cx))
        .child(i18n::tr("common:seeAll"))
}

/// L'en-tête d'une rangée : son titre (D3), et « Tout voir » poussé à droite.
pub fn row_header(id: &str, title: SharedString, see_all: Option<String>) -> Div {
    header(id, title, None, see_all)
        .pl(theme::ROW_GUTTER_DESKTOP)
        .pr(theme::ROW_GUTTER_DESKTOP)
}

/// Le même, aux gouttières d'un rail, avec la phrase qui suit son titre (`Rail::subtitle`).
pub fn row_header_animated(
    id: &str,
    title: SharedString,
    subtitle: Option<SharedString>,
    see_all: Option<String>,
    _: &mut Window,
    _: &mut App,
) -> Div {
    header(id, title, subtitle, see_all)
        .pl(super::GUTTER_LEFT)
        .pr(super::GUTTER_RIGHT)
}

/// L'écart entre l'en-tête et la piste (le reste des 18 points est à la piste : `TRACK_TOP`).
const HEADER_GAP: f32 = 8.0;
/// Au-dessus et au-dessous des cartes : la place de l'anneau d'une affiche levée, que la piste couperait.
pub const TRACK_TOP: f32 = 10.0;
pub const TRACK_FOOT: f32 = 12.0;
/// Sous une rangée : 56 points jusqu'au titre de la suivante.
pub const ROW_FOOT: f32 = 56.0 - TRACK_FOOT;

fn header(id: &str, title: SharedString, subtitle: Option<SharedString>, see_all: Option<String>) -> Div {
    let p = theme::palette();
    div()
        .flex()
        .items_end()
        .gap(px(14.0))
        .mb(px(HEADER_GAP))
        .child(
            div()
                .min_w_0()
                .text_scale(theme::title_at(TitleSize::D3, px(0.0)))
                .text_color(p.text_primary)
                .truncate()
                .child(theme::title_text(title)),
        )
        .children(subtitle.map(|subtitle| {
            div()
                .flex_none()
                .text_size(px(14.0))
                .line_height(px(22.0))
                .text_color(p.text_tertiary)
                .child(subtitle)
        }))
        .children(see_all.map(|path| see_all_link(id, path)))
}

/// Une flèche de rangée : sa bande dégradée dans la gouttière, et son disque de 34. `fade` : l'avancée de son fondu.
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
        .size(px(34.0))
        .rounded(theme::RADIUS_PILL)
        .bg(crate::motion::mix_rgba(p.surface_4, p.surface_3, level))
        .shadow(theme::elev_2())
        .cursor_pointer()
        .on_hover(move |hovered, window, cx| track(hovered, window, cx))
        .on_click(move |event, window, cx| {
            cx.stop_propagation();
            on_click(event, window, cx);
        })
        .child(icon(glyph, px(17.0), p.text_primary));
    let band = div()
        .absolute()
        .top_0()
        .bottom(px(48.0))
        // Dans la gouttière : la flèche ne mord pas sur la carte ouverte.
        .w(super::GUTTER_RIGHT)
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
    let (widths, vw, ratio) = match shape {
        CardShape::Poster => (sizes::poster_widths(size), sizes::POSTER_VW, 1.5),
        CardShape::Landscape => (sizes::episode_widths(size), sizes::EPISODE_VW, 9.0 / 16.0),
    };
    let width = sizes::fitted_width(widths, vw, viewport, super::GUTTER);
    let count = ((viewport - super::GUTTER) / (width + ROW_GAP)).ceil().max(1.0) as usize;
    let name = |part: &str, index: usize| SharedString::from(format!("rail-skeleton-{id}-{part}-{index}"));
    div()
        .w_full()
        .mb(px(ROW_FOOT))
        .overflow_hidden()
        .child(
            div()
                .flex()
                .items_center()
                .h(px(28.0))
                .mb(px(HEADER_GAP))
                .pl(super::GUTTER_LEFT)
                .child(skeleton(name("title", 0), px(220.0), px(20.0), theme::RADIUS_SM)),
        )
        .child(
            div()
                .flex()
                .gap(px(ROW_GAP))
                .pt(px(TRACK_TOP))
                .pb(px(TRACK_FOOT))
                .pl(super::GUTTER_LEFT)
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
                        .child(div().h(px(50.0)))
                })),
        )
}
