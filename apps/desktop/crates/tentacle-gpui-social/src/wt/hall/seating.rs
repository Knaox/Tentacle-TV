//! LE PLAN DE LA SALLE, règle PURE : combien de rangées, combien de fauteuils par rangée, à quelle taille —
//! pour deux comme pour douze, dans une fenêtre large comme étroite.
//!
//! Une seule rangée tant que les fauteuils y restent larges ; sinon plusieurs, celle du fond (près de
//! l'écran) la plus petite et la moins garnie, celle de devant la plus grande : la salle a de la profondeur.

/// La largeur d'un fauteuil de devant, et la moindre avant d'ouvrir une autre rangée.
pub const SEAT: f32 = 132.0;
const SEAT_MIN: f32 = 100.0;
pub const GAP: f32 = 12.0;
/// Une rangée derrière une autre rapetisse de tant ; jamais sous cette part.
const DEPTH: f32 = 0.86;
const DEEPEST: f32 = 0.64;
const ROWS_MAX: usize = 6;

/// Une rangée, du fond vers le devant.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Row {
    pub seats: usize,
    /// La largeur d'un fauteuil de cette rangée.
    pub seat: f32,
}

/// Les rangées de `seats` fauteuils dans `room` points de large, aucun plus large que `most` (`SEAT` d'office).
pub fn rows(seats: usize, room: f32, most: f32) -> Vec<Row> {
    if seats == 0 {
        return Vec::new();
    }
    let width = |per_row: usize| ((room - GAP * (per_row - 1) as f32) / per_row as f32).min(most);
    let least = SEAT_MIN.min(most * SEAT_MIN / SEAT);
    let count = (1..=ROWS_MAX)
        .find(|count| width(seats.div_ceil(*count)) >= least)
        .unwrap_or(ROWS_MAX);
    let front = width(seats.div_ceil(count)).max(48.0);
    // Les rangées du fond reçoivent le compte rond, celles de devant le reste : 12 → 6 et 6, 13 → 6 et 7.
    let (each, extra) = (seats / count, seats % count);
    (0..count)
        .map(|rank| Row {
            seats: each + usize::from(rank >= count - extra),
            seat: (front * DEPTH.powi((count - 1 - rank) as i32).max(DEEPEST)).floor(),
        })
        .filter(|row| row.seats > 0)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shape(seats: usize, room: f32) -> Vec<(usize, f32)> {
        rows(seats, room, SEAT)
            .into_iter()
            .map(|row| (row.seats, row.seat))
            .collect()
    }

    #[test]
    fn two_or_five_people_sit_in_one_row_of_full_seats() {
        assert_eq!(shape(2, 1072.0), [(2, 132.0)]);
        assert_eq!(shape(5, 1072.0), [(5, 132.0)]);
        // La même salle à 960 de large, colonne repliée puis dépliée.
        assert_eq!(shape(5, 744.0), [(5, 132.0)]);
        assert_eq!(shape(5, 584.0), [(5, 107.0)]);
        assert!(rows(0, 1000.0, SEAT).is_empty());
        // Une fenêtre basse : les mêmes places, plus petites, sur la même rangée.
        let small = rows(3, 736.0, 88.0);
        assert_eq!((small.len(), small[0].seat), (1, 88.0));
    }

    #[test]
    fn twelve_people_and_an_empty_seat_fill_two_rows_the_front_one_larger() {
        assert_eq!(shape(13, 1072.0), [(6, 113.0), (7, 132.0)]);
        let narrow = rows(13, 744.0, SEAT);
        assert_eq!(narrow.iter().map(|row| row.seats).sum::<usize>(), 13);
        assert_eq!(narrow.len(), 3);
    }

    #[test]
    fn nobody_is_lost_and_no_row_leaves_the_room() {
        for seats in 1..=80 {
            for room in [420.0, 744.0, 1072.0, 1800.0] {
                let rows = rows(seats, room, SEAT);
                assert_eq!(rows.iter().map(|row| row.seats).sum::<usize>(), seats);
                for row in &rows {
                    let wide = row.seats as f32 * row.seat + GAP * (row.seats - 1) as f32;
                    assert!(wide <= room + 1.0 || row.seat <= 48.0, "{seats} dans {room} : {row:?}");
                }
                assert!(rows.windows(2).all(|pair| pair[0].seat <= pair[1].seat));
            }
        }
    }
}
