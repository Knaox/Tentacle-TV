//! LES MESURES de la carte ouverte. PUR.

/// LA LARGEUR de la carte ouverte, part de la fenêtre. La seule constante à changer pour la régler :
/// l'ouverture dans une rangée, l'aperçu posé sur une grille et la vidéo s'y calent.
pub const OPEN_SHARE: f32 = 0.33;

/// Elle garde une allure d'image : jamais plus étroite que 16:9 (une petite fenêtre), ni plus plate que
/// ceci (une très grande) — la bande-annonce la remplit, recadrée.
const NARROWEST: f32 = 16.0 / 9.0;
const FLATTEST: f32 = 2.25;

/// La largeur d'une carte ouverte haute de `height`, dans une fenêtre large de `window`.
pub fn open_width(window: f32, height: f32) -> f32 {
    (window * OPEN_SHARE)
        .clamp(height * NARROWEST, height * FLATTEST)
        .round()
}

/// L'aperçu posé AU-DESSUS d'une grille (rien ne peut s'y écarter) : sa taille, en 16:9.
pub fn floating_size(window: (f32, f32), card: f32) -> (f32, f32) {
    let (width, height) = window;
    let wide = (width * OPEN_SHARE)
        .max(card * 1.2)
        .min(width - 32.0)
        .min((height - 80.0) / 9.0 * 16.0);
    (wide.round(), (wide * 9.0 / 16.0).round())
}

/// Où il se pose, centré sur sa carte et rentré dans la page : `(gauche, haut)`. `card` et `page` :
/// `(gauche, haut, largeur, hauteur)` dans la fenêtre.
pub fn floating_place(card: [f32; 4], page: [f32; 4], (width, height): (f32, f32)) -> (f32, f32) {
    const MARGIN: f32 = 12.0;
    let along = |at: f32, length: f32, size: f32, from: f32, room: f32| {
        let (low, high) = (from + MARGIN, from + room - size - MARGIN);
        (at + (length - size) / 2.0).clamp(low, high.max(low)).round()
    };
    (
        along(card[0], card[2], width, page[0], page[2]),
        along(card[1], card[3], height, page[1], page[3]),
    )
}

/// La piste d'une rangée, au repos (aucune carte ouverte).
#[derive(Clone, Copy, Debug)]
pub struct Track {
    /// La largeur visible, et ce qu'on a défilé.
    pub width: f32,
    pub offset: f32,
    /// Où commence la première carte ; la marge à garder à droite.
    pub lead: f32,
    pub trail: f32,
    /// D'une carte à la suivante.
    pub stride: f32,
}

/// Le défilement qui montre ENTIÈRE la carte `index` une fois large de `open`. `pointer` : où est la souris
/// sur la piste ; la carte ne lui échappe jamais — au bord droit, elle va plutôt jusqu'au bord.
pub fn reveal(track: Track, index: usize, open: f32, pointer: Option<f32>) -> f32 {
    let left = track.lead + index as f32 * track.stride;
    let trail = pointer.map_or(track.trail, |at| track.trail.min((track.width - at - 6.0).max(0.0)));
    let low = left + open + trail - track.width;
    // Coupée à gauche : elle revient à sa place. Une piste trop étroite montre d'abord son début.
    track.offset.max(low).min(left - track.lead).max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_third_of_the_reference_window_is_sixteen_by_nine() {
        // 1440 : l'affiche de 178 × 267 de la maquette s'ouvre à 475.
        assert_eq!(open_width(1440.0, 267.0), 475.0);
        assert!((475.0 / 267.0 - 16.0 / 9.0_f32).abs() < 0.01);
    }

    #[test]
    fn it_never_gets_narrower_than_a_picture_nor_flat() {
        assert_eq!(open_width(960.0, 227.0), (227.0_f32 * 16.0 / 9.0).round());
        assert_eq!(open_width(3440.0, 285.0), (285.0_f32 * 2.25).round());
        assert_eq!(open_width(1920.0, 285.0), 634.0);
    }

    const TRACK: Track = Track {
        width: 1206.0,
        offset: 0.0,
        lead: 34.0,
        trail: 40.0,
        stride: 192.0,
    };

    #[test]
    fn a_card_that_opens_inside_the_row_does_not_move_it() {
        assert_eq!(reveal(TRACK, 0, 475.0, Some(100.0)), 0.0);
        assert_eq!(reveal(TRACK, 3, 475.0, Some(700.0)), 0.0);
    }

    #[test]
    fn at_the_right_edge_the_row_scrolls_to_show_it_whole() {
        // La sixième : de 994 à 1469 ; la piste s'arrête à 1206, moins la marge.
        assert_eq!(reveal(TRACK, 5, 475.0, Some(1080.0)), 303.0);
        // La souris tout au bord : la carte reste dessous.
        let at = reveal(TRACK, 5, 475.0, Some(1200.0));
        assert_eq!(at, 263.0);
        assert!(34.0 + 5.0 * 192.0 + 475.0 - at >= 1200.0);
    }

    #[test]
    fn a_card_cut_on_the_left_comes_back() {
        let scrolled = Track { offset: 250.0, ..TRACK };
        assert_eq!(reveal(scrolled, 1, 475.0, Some(20.0)), 192.0);
        // Une piste plus étroite que la carte : son début d'abord.
        let slim = Track { width: 400.0, ..TRACK };
        assert_eq!(reveal(slim, 2, 475.0, None), 384.0);
    }

    #[test]
    fn a_floating_preview_stays_in_the_page() {
        let size = floating_size((1440.0, 900.0), 178.0);
        assert_eq!(size, (475.0, 267.0));
        let page = [226.0, 0.0, 1206.0, 900.0];
        assert_eq!(floating_place([240.0, 300.0, 178.0, 267.0], page, size), (238.0, 300.0));
        assert_eq!(
            floating_place([1300.0, 780.0, 178.0, 267.0], page, size).0,
            1432.0 - 475.0 - 12.0
        );
    }
}
