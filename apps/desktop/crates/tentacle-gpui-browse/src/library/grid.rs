//! La GRILLE d'une bibliothèque — `LibraryGrid`, `gridMetrics.ts` du web : des affiches en
//! colonnes égales, FENÊTRÉE (seules les rangées proches de l'écran existent), qui demande la
//! page suivante en approchant de sa fin.
use std::rc::Rc;

use gpui::{AnyElement, App, Div, Entity, EntityId, div, prelude::*, px};
use tentacle_gpui_kit::cards::{CardSize, Seat, TitleCard, Watcher, density};
use tentacle_gpui_kit::motion::mover::mover;
use tentacle_gpui_kit::near::{Reach, may_build, near};

/// L'écart entre deux affiches (`.grid` : `gap: 22px 14px`), et entre deux rangées.
pub const GAP: f32 = 14.0;
pub const ROW_GAP: f32 = 22.0;
/// La légende sous l'affiche : 10 d'écart, deux lignes de 20.
const CAPTION: f32 = 50.0;
/// La plus petite affiche (`minmax(150px, 1fr)`, moins la place de notre barre de défilement : sept colonnes à
/// 1440, comme la maquette) ; un peu moins dans une page étroite.
const MIN_CARD: f32 = 128.0;
const MIN_CARD_WIDE: f32 = 148.0;
const WIDE_FROM: f32 = 640.0;
/// Les rangées gardées hors de l'écran, de chaque côté (un écran).
const OVERSCAN_SCREENS: f32 = 1.0;
/// Celles qui ont leur place dans une grille portée par sa page (`near`) : assez pour que la page se défile longtemps
/// sans se reconstruire. Une place vide ne coûte rien.
const PLACED_SCREENS: f32 = 3.0;

/// Ce qu'une grille dit de l'affiche visée : son image (`None` : le pointeur l'a quittée).
pub type Over = Watcher;

/// La clé d'une affiche qui peut paraître en fondu (`flock.rs`).
pub type Keyed = Rc<dyn Fn(EntityId) -> u64>;

/// Le nombre de colonnes d'une grille de `width` dans une fenêtre de `window_width`, à la taille de cartes du moment.
pub fn columns(width: f32, window_width: f32) -> usize {
    columns_at(density::current(), width, window_width)
}

/// La même, à une taille donnée. PUR.
pub fn columns_at(size: CardSize, width: f32, window_width: f32) -> usize {
    size.columns(normal_columns(width, window_width))
}

/// Celles de la taille normale.
fn normal_columns(width: f32, window_width: f32) -> usize {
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
    card_width * 1.5 + CAPTION + ROW_GAP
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
/// celles qui approchent de l'écran se construisent. `over` : prévenu de l'affiche visée. `keyed` : ses affiches
/// portent une clé, elles peuvent paraître en fondu.
pub fn poster_grid(
    cards: &[Entity<TitleCard>],
    columns: usize,
    stride: f32,
    rows: std::ops::Range<usize>,
    over: &Over,
    keyed: Option<&Keyed>,
) -> Div {
    let total = row_count(cards.len(), columns);
    let lines = rows.map(|row| {
        let start = row * columns;
        let end = (start + columns).min(cards.len());
        let (line, over, keyed) = (cards[start.min(end)..end].to_vec(), over.clone(), keyed.cloned());
        let line = near(px(stride - ROW_GAP), move |reach, window, cx| {
            seat(&line, columns, cx);
            let cells = line.iter().map(|card| {
                // Une ligne qui approche se construit en quelques images, avant qu'on la voie.
                if reach == Reach::Close && !card.read(cx).is_standing() && !may_build(window) {
                    return div().flex_none().w(card.read(cx).rest_width()).into_any_element();
                }
                let cell = cell(card, reach, &over, cx);
                match &keyed {
                    Some(key) => mover(key(card.entity_id()), cell).into_any_element(),
                    None => cell,
                }
            });
            let cells: Vec<AnyElement> = cells.collect();
            Some(div().w_full().flex().gap(px(GAP)).children(cells).into_any_element())
        });
        div()
            .absolute()
            .left_0()
            .right_0()
            .top(px(row as f32 * stride))
            .child(line)
    });
    div().relative().w_full().h(px(total as f32 * stride)).children(lines)
}

/// Dit à chaque affiche sa place : la ligne de celle qu'on survole se déroule. La première affiche distingue la
/// grille.
pub fn seat(cards: &[Entity<TitleCard>], columns: usize, cx: &mut App) {
    let Some(first) = cards.first().map(Entity::entity_id) else {
        return;
    };
    for (index, card) in cards.iter().enumerate() {
        card.update(cx, |card, _| card.set_seat(Some(Seat::of(first, index, columns, GAP))));
    }
}

/// Combien d'affiches de `card` tiennent dans une ligne de `width`.
pub fn across(width: f32, card: f32) -> usize {
    (((width + GAP) / (card + GAP) + 0.01).floor() as usize).max(1)
}

/// Une affiche dans sa case. Loin de l'écran, elle ne tient que sa place et son image.
pub fn cell(card: &Entity<TitleCard>, reach: Reach, over: &Over, cx: &mut App) -> AnyElement {
    let place = (reach == Reach::Held).then(|| card.read(cx).away(cx)).flatten();
    if let Some(place) = place {
        card.update(cx, |card, _| card.set_standing(false));
        return place;
    }
    let over = over.clone();
    card.update(cx, |card, _| {
        card.set_standing(true);
        card.watch(over);
    });
    div().flex_none().child(TitleCard::element(card, cx)).into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_reference_window_gives_seven_columns() {
        // La maquette à 1440 : 1132 pour la grille, sept affiches de 149,7.
        assert_eq!(columns(1132.0, 1206.0), 7);
        assert!((card_width(1132.0, 7) - 149.714).abs() < 0.01);
        assert!((row_stride(card_width(1132.0, 7)) - 296.57).abs() < 0.01);
        // La fenêtre la plus petite : 794, quatre affiches.
        assert_eq!(columns(794.0, 868.0), 4);
        assert_eq!(columns(526.0, 600.0), 3);
    }

    #[test]
    fn the_three_sizes_differ_at_every_width() {
        // Une fenêtre de 960, colonne ouverte (page de 726), à une de 3840, colonne fermée.
        for page in 700..=3840_u16 {
            let (page, room) = (f32::from(page), f32::from(page) - 74.0);
            let width = |size| card_width(room, columns_at(size, room, page));
            let [small, medium, large] = [CardSize::Small, CardSize::Medium, CardSize::Large].map(width);
            assert!(
                small * 1.16 < medium && medium * 1.16 < large,
                "{page} : {small}, {medium}, {large}"
            );
        }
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
