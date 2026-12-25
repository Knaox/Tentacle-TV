//! TENTACLE (retouche n° 2) — CE QU'UN CRAN DE MOLETTE VAUT, en lignes.
//!
//! « Nombre de lignes à faire défiler à chaque fois » (Paramètres › Souris) va de 1 à 100, ou « un écran à la fois » :
//! Windows rend alors `WHEEL_PAGESCROLL`, `u32::MAX`. D'origine GPUI multipliait par ce nombre — un cran envoyait la
//! page à quatre milliards de lignes, tout en bas.

/// Un cran de roue, en unités de Windows (`WHEEL_DELTA`) ; une molette haute résolution en envoie des fractions.
const NOTCH: f32 = 120.0;
/// « Un écran à la fois » (`WHEEL_PAGESCROLL`).
const ONE_SCREEN: u32 = u32::MAX;
/// La hauteur d'une ligne de GPUI (16 points × 1,618) et la part de l'écran qui défile (les navigateurs en gardent un
/// huitième, pour qu'on retrouve sa place).
const LINE: f32 = 25.9;
const SCREEN_SHARE: f32 = 0.875;

/// Les lignes d'un message de molette : `turn` (signé, 120 par cran), le réglage du système, et la longueur visible de
/// la fenêtre dans le sens du défilement, en points.
pub(crate) fn lines(turn: i16, setting: u32, visible: f32) -> f32 {
    let per_notch = if setting == ONE_SCREEN {
        (visible * SCREEN_SHARE / LINE).max(1.0)
    } else {
        setting as f32
    };
    f32::from(turn) / NOTCH * per_notch
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_notch_is_the_number_of_lines_of_the_system() {
        assert_eq!(lines(120, 3, 900.0), 3.0);
        assert_eq!(lines(-240, 5, 900.0), -10.0);
        // Une molette haute résolution : des huitièmes de cran.
        assert_eq!(lines(-15, 3, 900.0), -0.375);
        // « 0 ligne » : la molette ne défile pas.
        assert_eq!(lines(120, 0, 900.0), 0.0);
    }

    #[test]
    fn one_screen_at_a_time_stays_within_the_screen() {
        let points = lines(-120, u32::MAX, 900.0) * LINE;
        assert!((-900.0..-700.0).contains(&points), "{points}");
        // Une fenêtre minuscule défile quand même.
        assert_eq!(lines(120, u32::MAX, 10.0), 1.0);
    }
}
