//! TENTACLE (retouche n° 12) — LA FENÊTRE TIENT DANS SON ÉCRAN, barre de titre comprise.
//!
//! La taille demandée est celle de la PAGE ; GPUI la borne à la zone de travail, puis ajoute le cadre et la barre de
//! titre AUTOUR. Un portable de 1920 × 1080 à 150 % (1280 × 720 points, le réglage d'office de la plupart) est plus petit
//! que les 1440 × 900 de l'app : la fenêtre s'y ouvrait avec les deux tiers de sa barre de titre au-dessus de l'écran, et
//! le bas de la page sous la barre des tâches.

/// Gauche, haut, droite, bas, en pixels de l'écran.
pub(crate) type Edges = [i32; 4];

/// La fenêtre entière (cadre compris), ramenée dans la zone de travail : rétrécie si elle ne tient pas, puis poussée.
pub(crate) fn fit(window: Edges, area: Edges) -> Edges {
    let axis = |from: i32, to: i32, low: i32, high: i32| {
        let length = (to - from).min(high - low);
        let from = from.clamp(low, high - length);
        (from, from + length)
    };
    let (left, right) = axis(window[0], window[2], area[0], area[2]);
    let (top, bottom) = axis(window[1], window[3], area[1], area[3]);
    [left, top, right, bottom]
}

/// La taille minimale d'une fenêtre, jamais plus grande que la zone de travail : agrandie, elle débordait sinon sous la
/// barre des tâches d'un petit écran.
pub(crate) fn smallest(asked: (i32, i32), area: Edges) -> (i32, i32) {
    (asked.0.min(area[2] - area[0]), asked.1.min(area[3] - area[1]))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 1920 × 1080 à 150 %, la barre des tâches (48 points) en bas.
    const LAPTOP: Edges = [0, 0, 1920, 1008];

    #[test]
    fn on_a_laptop_the_title_bar_stays_on_the_screen() {
        // La page bornée à la zone de travail, plus 24 et 58 pixels de cadre, moitié de chaque côté.
        assert_eq!(fit([-12, -29, 1932, 1037], LAPTOP), LAPTOP);
        // À peine trop haute : seule la hauteur change.
        assert_eq!(fit([200, -20, 1700, 1000], LAPTOP), [200, 0, 1700, 1008]);
    }

    #[test]
    fn a_window_that_fits_does_not_move() {
        let window = [548, 241, 2012, 1200];
        assert_eq!(fit(window, [0, 0, 2560, 1392]), window);
    }

    #[test]
    fn another_screen_has_its_own_corner() {
        // À gauche de l'écran principal, décalé vers le bas.
        let area = [-1920, 200, 0, 1240];
        assert_eq!(fit([-1950, 150, 20, 1300], area), area);
        assert_eq!(fit([-400, 1000, 400, 1500], area), [-800, 740, 0, 1240]);
    }

    #[test]
    fn the_smallest_size_yields_to_a_small_screen() {
        assert_eq!(smallest((976, 639), [0, 0, 1097, 577]), (976, 577));
        assert_eq!(smallest((976, 639), LAPTOP), (976, 639));
    }
}
