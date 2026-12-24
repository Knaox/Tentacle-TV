//! Les PIÈCES d'une rangée : son en-tête, son squelette d'attente.
use gpui::{App, Div, SharedString, Stateful, Window, div, prelude::*, px};

use crate::cards::CardShape;
use crate::cards::sizes::{self, CardSize, ROW_GAP};
use crate::components::skeleton;
use crate::theme::{self, TextScaleExt, TitleSize, WEIGHT_SEMIBOLD};
use crate::{i18n, route};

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
