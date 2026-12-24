//! LA LIGNE QUI SE DÉROULE (24/12, Damien : « au lieu de juste se dérouler ») : dans une grille aussi, la carte
//! survolée s'ouvre et ses voisines s'écartent. Une ligne ne défile pas : la carte ouverte prend un nombre ENTIER de
//! colonnes, chaque voisine se pose sur une autre colonne, avec sa légende et à sa taille ; celles qui n'en ont plus
//! sortent en fondu par le bord le plus proche. Les autres lignes ne bougent pas, la page non plus.
//!
//! Une grille dit à chaque carte sa place : `card.set_seat(Some(Seat::of(grille, rang, colonnes, écart)))`. Ce qui est
//! sous une carte mais n'est pas d'elle (une légende de l'hôte) la suit par `cards::aside`. Les calculs sont purs.
use std::hash::{DefaultHasher, Hash, Hasher};

use gpui::{App, Entity, EntityId, WeakEntity};

use super::turn;
use crate::cards::TitleCard;
use crate::theme;

/// L'allure de la carte ouverte : celle d'une image, à la colonne près.
const PICTURE: f32 = 16.0 / 9.0;

/// La place d'une carte dans sa grille.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seat {
    /// Sa ligne, la même pour toutes ses voisines.
    line: u64,
    column: usize,
    columns: usize,
    /// L'écart de deux colonnes.
    gap: f32,
}

impl Seat {
    /// La carte de rang `index` dans `grid` (ce qui la distingue des autres), sur `columns` colonnes.
    pub fn of(grid: impl Hash, index: usize, columns: usize, gap: f32) -> Self {
        let columns = columns.max(1);
        let mut hasher = DefaultHasher::new();
        grid.hash(&mut hasher);
        (index / columns).hash(&mut hasher);
        Self {
            line: hasher.finish(),
            column: index % columns,
            columns,
            gap,
        }
    }

    /// Une carte de cette largeur peut-elle s'y ouvrir ? Il lui faut au moins deux colonnes.
    pub(super) fn holds(&self) -> bool {
        self.columns >= 2
    }

    fn stride(&self, width: f32) -> f32 {
        width + self.gap
    }

    /// Les colonnes que prend une affiche ouverte.
    fn span(&self, width: f32) -> usize {
        let wanted = ((width * 1.5 * PICTURE + self.gap) / self.stride(width)).round() as usize;
        wanted.clamp(2, self.columns.max(2))
    }

    /// Sa largeur, ouverte.
    pub(super) fn open_width(&self, width: f32) -> f32 {
        self.span(width) as f32 * self.stride(width) - self.gap
    }
}

/// La première colonne de la carte ouverte. `shown` : la colonne où on la voit (une voisine l'a peut-être écartée) ;
/// la souris y est, elle doit y rester. PUR.
fn first_column(column: usize, shown: usize, span: usize, columns: usize) -> usize {
    let last = columns.saturating_sub(span);
    column
        .min(last)
        .clamp((shown + 1).saturating_sub(span), shown)
        .min(last)
}

/// De combien de colonnes la carte `column` s'écarte quand `opened` s'ouvre de `first` sur `span` colonnes, et si
/// elle sort de la ligne. PUR.
fn step_aside(column: usize, (opened, first, span): (usize, usize, usize), columns: usize) -> (i32, bool) {
    let [column, opened, first, span, columns] = [column, opened, first, span, columns].map(|n| n as i32);
    let shift = if column > opened {
        first + span - 1 - opened
    } else {
        first - opened
    };
    (shift, !(0..columns).contains(&(column + shift)) && column != opened)
}

/// Où est une carte par rapport à sa place, à cet instant.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Aside {
    /// En colonnes.
    pub columns: f32,
    /// Sortie de la ligne (0 à 1).
    pub gone: f32,
}

/// Les cartes d'une grille qui s'ouvrent ou se referment.
#[derive(Default)]
pub(super) struct Lines(Vec<WeakEntity<TitleCard>>);

impl Lines {
    pub(super) fn add(&mut self, card: &WeakEntity<TitleCard>, cx: &App) {
        self.0.retain(|other| {
            other != card
                && other
                    .upgrade()
                    .is_some_and(|other| other.read(cx).unrolled().is_some_and(|(_, share)| share > 0.0))
        });
        self.0.push(card.clone());
    }

    /// Ce que les AUTRES cartes de sa ligne font à celle-ci.
    fn push(&self, me: EntityId, seat: Seat, cx: &App) -> Aside {
        let mut aside = Aside::default();
        for card in self.0.iter().filter(|card| card.entity_id() != me) {
            let Some(card) = card.upgrade() else { continue };
            let card = card.read(cx);
            let (Some(other), Some((first, share))) = (card.seat(), card.unrolled()) else {
                continue;
            };
            if other.line == seat.line && share > 0.0 {
                let opened = (other.column, first, other.span(f32::from(card.rest_width())));
                aside.add(step_aside(seat.column, opened, seat.columns), share);
            }
        }
        aside
    }
}

impl Aside {
    fn add(&mut self, (shift, gone): (i32, bool), share: f32) {
        self.columns += shift as f32 * share;
        if gone {
            self.gone = (self.gone + share).min(1.0);
        }
    }
}

impl TitleCard {
    /// Sa place dans sa grille ; `None` : elle n'est pas dans une grille, ou rien ne doit s'y ouvrir.
    pub fn set_seat(&mut self, seat: Option<Seat>) {
        self.seat = seat;
    }

    pub(super) fn seat(&self) -> Option<Seat> {
        self.seat
    }

    /// Dans une grille : la première colonne de la carte ouverte, et l'avancée de son ouverture.
    pub(super) fn unrolled(&self) -> Option<(usize, f32)> {
        Some((self.first?, self.open.value(theme::ease_out())))
    }

    /// Elle va s'ouvrir : où, d'après la colonne où on la voit.
    /// `lines` : `turn` les prête, il est en train de changer.
    pub(super) fn choose_columns(&mut self, lines: &Lines, cx: &App) {
        let Some(seat) = self.seat else { return };
        // Encore à demi ouverte : elle se rouvre là où elle était.
        if self.first.is_some() && self.open.value(theme::ease_out()) > 0.0 {
            return;
        }
        let shown = (seat.column as f32 + self.beside(Some(lines), cx).columns)
            .round()
            .max(0.0) as usize;
        let span = seat.span(f32::from(self.width));
        self.first = Some(first_column(seat.column, shown, span, seat.columns));
    }

    /// Où elle est par rapport à sa place : poussée par une voisine, ou reculée pour s'ouvrir.
    pub(in crate::cards) fn aside(&self, cx: &App) -> Aside {
        if self.seat.is_none() {
            return Aside::default();
        }
        self.beside(turn::lines(cx), cx)
    }

    fn beside(&self, lines: Option<&Lines>, cx: &App) -> Aside {
        let Some(seat) = self.seat else {
            return Aside::default();
        };
        let mut aside = lines.map_or(Aside::default(), |lines| lines.push(self.me, seat, cx));
        if let Some((first, share)) = self.unrolled() {
            let opened = (seat.column, first, seat.span(f32::from(self.width)));
            aside.add(step_aside(seat.column, opened, seat.columns), share);
        }
        aside
    }

    /// Le même écart, en points ; et ce qu'il reste d'elle.
    pub(in crate::cards) fn drift(&self, cx: &App) -> (f32, f32) {
        let aside = self.aside(cx);
        let stride = self.seat.map_or(0.0, |seat| seat.stride(f32::from(self.width)));
        // Sortie avant d'atteindre le bord : rien ne passe sous la colonne de l'app.
        (aside.columns * stride, 1.0 - (aside.gone * 1.7).min(1.0))
    }
}

/// L'écart de la carte (points) et son opacité, pour ce que son hôte dessine sous elle.
pub fn aside(card: &Entity<TitleCard>, cx: &App) -> (f32, f32) {
    card.read(cx).drift(cx)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Sept affiches de 150 tous les 164, comme à 1440.
    const COLUMNS: usize = 7;

    fn landed(opened: usize, shown: usize) -> (usize, Vec<Option<i32>>) {
        let first = first_column(opened, shown, 3, COLUMNS);
        let places = (0..COLUMNS).map(|column| {
            let (shift, gone) = step_aside(column, (opened, first, 3), COLUMNS);
            (!gone).then_some(column as i32 + shift)
        });
        (first, places.collect())
    }

    #[test]
    fn a_poster_unrolls_over_whole_columns() {
        let seat = Seat::of("films", 9, COLUMNS, 14.0);
        assert_eq!((seat.column, seat.span(150.0)), (2, 3));
        assert_eq!(seat.open_width(150.0), 478.0);
        // Même ligne pour ses voisines, une autre pour la suivante, et pour une autre grille.
        assert_eq!(seat.line, Seat::of("films", 13, COLUMNS, 14.0).line);
        assert_ne!(seat.line, Seat::of("films", 14, COLUMNS, 14.0).line);
        assert_ne!(seat.line, Seat::of("séries", 9, COLUMNS, 14.0).line);
        // Deux colonnes : elle les prend. Une seule : rien ne s'ouvre.
        assert_eq!(Seat::of("films", 0, 2, 14.0).span(150.0), 2);
        assert!(!Seat::of("films", 0, 1, 14.0).holds());
    }

    #[test]
    fn its_neighbours_land_on_columns_and_the_last_ones_leave() {
        let (first, places) = landed(2, 2);
        assert_eq!(first, 2);
        assert_eq!(places, [Some(0), Some(1), Some(2), Some(5), Some(6), None, None]);
    }

    #[test]
    fn at_the_end_of_the_line_it_unrolls_to_the_left() {
        let (first, places) = landed(6, 6);
        assert_eq!(first, 4);
        assert_eq!(places, [None, None, Some(0), Some(1), Some(2), Some(3), Some(4)]);
        let (first, places) = landed(5, 5);
        assert_eq!(first, 4);
        assert_eq!(places, [None, Some(0), Some(1), Some(2), Some(3), Some(4), None]);
    }

    #[test]
    fn whatever_is_hovered_opens_under_the_mouse() {
        for opened in 0..COLUMNS {
            for shown in 0..COLUMNS {
                let first = first_column(opened, shown, 3, COLUMNS);
                assert!(
                    (first..first + 3).contains(&shown) && first + 3 <= COLUMNS,
                    "{opened} vue en {shown} : {first}"
                );
            }
        }
    }

    #[test]
    fn no_two_cards_ever_share_a_column() {
        for opened in 0..COLUMNS {
            for shown in 0..COLUMNS {
                let (first, places) = landed(opened, shown);
                let mut taken: Vec<i32> = places
                    .into_iter()
                    .enumerate()
                    .filter(|(column, _)| *column != opened)
                    .filter_map(|(_, place)| place)
                    .chain((first..first + 3).map(|column| column as i32))
                    .collect();
                taken.sort_unstable();
                let count = taken.len();
                taken.dedup();
                assert_eq!(taken.len(), count, "{opened} vue en {shown}");
            }
        }
    }

    #[test]
    fn a_relay_does_not_flash_a_card_that_stays_out() {
        let mut aside = Aside::default();
        aside.add((2, true), 0.6);
        aside.add((2, true), 0.4);
        assert_eq!((aside.columns, aside.gone), (2.0, 1.0));
    }
}
