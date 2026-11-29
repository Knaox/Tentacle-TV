//! Les TUILES de raccourci : une grille `square` dont aucune case n'a d'image — les genres de la page de demandes
//! (`GenreShortcuts`, CEF). Pas des carrés : une GRILLE qui remplit la largeur (2, 3, 4 puis 6
//! colonnes), des tuiles de 56 points, le mot en bas à gauche (`text-sm font-bold`), chacune à son
//! ton de marque en dégradé, tour à tour (`TONES`) ; elles montent de 2 points au survol.
use gpui::{AnyElement, Context, Div, Rgba, div, linear_color_stop, linear_gradient, prelude::*, px};
use tentacle_client::ViewGridItem;
use tentacle_gpui_kit::bench;
use tentacle_gpui_kit::theme::{self, WEIGHT_BOLD};

use crate::look;
use crate::pane::Pane;

/// `gap-2.5`.
const GAP: f32 = 10.0;
/// `h-14`.
const HEIGHT: f32 = 56.0;

/// Les colonnes de la grille pour la largeur du bloc (`grid-cols-2 sm:3 md:4 lg:6`, lus sur la page
/// du bureau : la page fait la largeur de la fenêtre moins ses marges).
pub(super) fn columns(width: f32) -> usize {
    match width {
        w if w >= 960.0 => 6,
        w if w >= 700.0 => 4,
        w if w >= 560.0 => 3,
        _ => 2,
    }
}

/// `TONES[i % 4]` : quatre dégradés à 135° de la marque, puis des remplissages du thème.
fn tone(index: usize) -> gpui::Background {
    let p = theme::palette();
    let with = |color: Rgba, alpha: f32| Rgba { a: alpha, ..color };
    let (from, to) = match index % 4 {
        0 => (with(p.brand, 0.45), with(p.brand, 0.12)),
        1 => (with(p.brand_accent, 0.40), with(p.brand, 0.10)),
        2 => (with(p.brand, 0.30), with(p.brand_accent, 0.22)),
        _ => (p.fill_strong, p.fill_soft),
    };
    linear_gradient(135.0, linear_color_stop(from, 0.0), linear_color_stop(to, 1.0))
}

impl Pane {
    /// La grille des tuiles ; `width` : la largeur mesurée du bloc (inconnue au premier dessin).
    pub(super) fn shortcut_tiles(
        &mut self,
        key: &str,
        items: &[&ViewGridItem],
        width: Option<f32>,
        cx: &mut Context<Self>,
    ) -> Div {
        let p = theme::palette();
        let columns = columns(width.unwrap_or(1376.0));
        #[allow(clippy::cast_precision_loss)]
        let tile_width = width.map(|width| ((width - GAP * (columns as f32 - 1.0)) / columns as f32).floor());
        let tiles = items.iter().enumerate().map(|(index, item)| -> AnyElement {
            let scope = format!("{key}/{}", item.id);
            let open = item.open.clone().filter(|open| !open.disabled);
            let clickable = open.is_some();
            let tile = div()
                .id(look::id(&scope, "tile"))
                .relative()
                .h(px(HEIGHT))
                .px(px(12.0))
                .pb(px(8.0))
                .flex()
                .items_end()
                .rounded(theme::RADIUS_XL)
                .bg(tone(index))
                // `ring-1 ring-border-subtle` : un anneau d'un point autour de la tuile.
                .shadow(vec![gpui::BoxShadow {
                    color: p.border_subtle.into(),
                    offset: gpui::point(px(0.0), px(0.0)),
                    blur_radius: px(0.0),
                    spread_radius: px(1.0),
                    inset: false,
                }])
                .text_size(px(14.0))
                .line_height(px(20.0))
                .font_weight(WEIGHT_BOLD)
                .text_color(p.text_primary)
                .children(bench::probe(format!("ext.item.{}", item.id)))
                .child(div().min_w_0().truncate().child(item.title.clone()))
                .when_some(tile_width, |tile, width| tile.w(px(width)))
                .when(tile_width.is_none(), |tile| tile.w(px(120.0)))
                .when(clickable, |tile| {
                    tile.cursor_pointer()
                        .hover(|style| style.top(px(-2.0)))
                        .on_click(cx.listener(move |pane, _, _, cx| {
                            if let Some(open) = &open {
                                pane.act(open, &scope, Default::default(), None, cx);
                            }
                        }))
                });
            tile.into_any_element()
        });
        div().w_full().flex().flex_wrap().gap(px(GAP)).children(tiles)
    }
}

#[cfg(test)]
mod tests {
    use super::columns;

    #[test]
    fn the_grid_fills_its_width_like_the_reference() {
        assert_eq!(columns(1376.0), 6);
        assert_eq!(columns(800.0), 4);
        assert_eq!(columns(600.0), 3);
        assert_eq!(columns(400.0), 2);
    }
}
