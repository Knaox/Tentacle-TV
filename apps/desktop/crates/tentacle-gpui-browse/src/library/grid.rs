//! La GRILLE d'une bibliothèque — `LibraryGrid`, `gridMetrics.ts` du web : des affiches en
//! colonnes égales, FENÊTRÉE (seules les rangées proches de l'écran existent), qui demande la
//! page suivante en approchant de sa fin.
use gpui::{AnyElement, App, Div, Entity, div, prelude::*, px};
use tentacle_gpui_kit::cards::TitleCard;
use tentacle_gpui_kit::near::{Reach, near};

/// L'écart entre deux affiches, et entre deux rangées (`GAP`).
pub const GAP: f32 = 16.0;
/// La légende sous l'affiche : 10 d'écart, deux lignes (20 + 2 + 16).
const CAPTION: f32 = 48.0;
/// La plus petite affiche (`minmax(180px, 1fr)` dès 768 de large, 150 en dessous).
const MIN_CARD: f32 = 150.0;
const MIN_CARD_WIDE: f32 = 180.0;
const WIDE_FROM: f32 = 768.0;
/// Les rangées gardées hors de l'écran, de chaque côté (un écran).
const OVERSCAN_SCREENS: f32 = 1.0;
/// Celles qui ont leur place dans une grille portée par sa page (`near`) : assez pour que la page se défile longtemps
/// sans se reconstruire. Une place vide ne coûte rien.
const PLACED_SCREENS: f32 = 3.0;

/// Le nombre de colonnes d'une grille de `width` dans une fenêtre de `window_width`.
pub fn columns(width: f32, window_width: f32) -> usize {
    let min = if window_width >= WIDE_FROM {
        MIN_CARD_WIDE
    } else {
        MIN_CARD
    };
    (((width + GAP) / (min + GAP)).floor() as usize).max(1)
}

/// La largeur d'une affiche : les colonnes se partagent la grille, écarts déduits.
pub fn card_width(width: f32, columns: usize) -> f32 {
    (width - GAP * (columns.saturating_sub(1)) as f32) / columns as f32
}

/// La hauteur d'une rangée, son écart compris.
pub fn row_stride(card_width: f32) -> f32 {
    card_width * 1.5 + CAPTION + GAP
}

pub fn row_count(cards: usize, columns: usize) -> usize {
    cards.div_ceil(columns.max(1))
}

/// Les rangées à monter : celles de l'écran et un écran de marge de chaque côté. `top` : le haut
/// de l'écran dans le repère de la grille (négatif tant que la grille est plus bas).
pub fn visible_rows(rows: usize, top: f32, view: f32, stride: f32) -> std::ops::Range<usize> {
    rows_within(OVERSCAN_SCREENS, rows, top, view, stride)
}

/// Les rangées à poser dans `poster_grid`, qui ne construit que celles qui approchent.
pub fn placed_rows(rows: usize, top: f32, view: f32, stride: f32) -> std::ops::Range<usize> {
    rows_within(PLACED_SCREENS, rows, top, view, stride)
}

fn rows_within(screens: f32, rows: usize, top: f32, view: f32, stride: f32) -> std::ops::Range<usize> {
    if rows == 0 || stride <= 0.0 {
        return 0..0;
    }
    let margin = view * screens;
    let first = ((top - margin) / stride).floor().max(0.0) as usize;
    let last = ((top + view + margin) / stride).ceil().max(0.0) as usize;
    first.min(rows)..last.min(rows)
}

/// La grille : sa hauteur est celle de TOUTES ses rangées ; seules celles de `rows` sont posées, et seules
/// celles qui approchent de l'écran se construisent.
pub fn poster_grid(cards: &[Entity<TitleCard>], columns: usize, stride: f32, rows: std::ops::Range<usize>) -> Div {
    let total = row_count(cards.len(), columns);
    let lines = rows.map(|row| {
        let start = row * columns;
        let end = (start + columns).min(cards.len());
        let line = cards[start..end].to_vec();
        let line = near(px(stride - GAP), move |reach, _, cx| Some(poster_line(line, reach, cx)));
        div()
            .absolute()
            .left_0()
            .right_0()
            .top(px(row as f32 * stride))
            .child(line)
    });
    div().relative().w_full().h(px(total as f32 * stride)).children(lines)
}

/// Une rangée d'affiches. Loin de l'écran, chacune ne tient que sa place et son image.
fn poster_line(cards: Vec<Entity<TitleCard>>, reach: Reach, cx: &App) -> AnyElement {
    let line = cards.into_iter().map(|card| {
        let place = (reach == Reach::Held).then(|| card.read(cx).away(cx)).flatten();
        place.unwrap_or_else(|| TitleCard::element(&card, cx))
    });
    div().w_full().flex().gap(px(GAP)).children(line).into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_reference_window_gives_seven_columns() {
        // La grille de 1368 de la référence (fenêtre de 1440) : sept affiches de 181,7.
        assert_eq!(columns(1368.0, 1432.0), 7);
        assert!((card_width(1368.0, 7) - 181.714).abs() < 0.01);
        // Une rangée : 272,6 + 48 + 16.
        assert!((row_stride(card_width(1368.0, 7)) - 336.57).abs() < 0.01);
        assert_eq!(columns(600.0, 640.0), 3);
    }

    #[test]
    fn the_top_of_the_page_mounts_the_first_rows_only() {
        // Grille 500 points sous le haut de l'écran, écran de 900 : les rangées jusqu'à 1300.
        assert_eq!(visible_rows(40, -500.0, 900.0, 337.0), 0..4);
        assert_eq!(visible_rows(2, -500.0, 900.0, 337.0), 0..2);
    }

    #[test]
    fn scrolling_moves_the_window_and_keeps_a_margin() {
        let rows = visible_rows(100, 5000.0, 900.0, 337.0);
        assert_eq!(rows, 12..21);
        assert_eq!(visible_rows(15, 50_000.0, 900.0, 337.0), 15..15);
        assert_eq!(row_count(22, 7), 4);
    }
}
