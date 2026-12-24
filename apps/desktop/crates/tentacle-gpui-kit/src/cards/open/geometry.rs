//! LES MESURES de la carte ouverte. PUR.

/// LA LARGEUR de la carte ouverte, part de la fenêtre. La seule constante à changer pour la régler :
/// l'ouverture dans une rangée et sa vidéo s'y calent.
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

/// L'aperçu posé AU-DESSUS d'une grille (rien ne peut s'y écarter) : la hauteur de l'affiche, et la largeur de
/// colonnes ENTIÈRES — ni le titre du dessus, ni les légendes du dessous, ni une moitié d'affiche ne sont coupés.
/// `card` : l'image de la carte ; `gap` : l'écart de deux colonnes.
pub fn floating_size(page: f32, (width, height): (f32, f32), gap: f32) -> (f32, f32) {
    let room = page - EDGE * 2.0;
    let across = |columns: f32| columns * (width + gap) - gap;
    let wanted = ((height * NARROWEST + gap) / (width + gap)).round().max(1.0);
    if across(wanted) <= room {
        return (across(wanted).round(), height.round());
    }
    // Une page étroite : ce qu'elle a, sans l'aplatir.
    ((height * NARROWEST).min(room).round(), height.round())
}

/// La marge gardée au bord de la page, quand l'aperçu ne tombe pas sur les colonnes.
const EDGE: f32 = 12.0;

/// Où il se pose : sur les colonnes, sa carte au milieu, au bord de la page sa carte à un bout ; à la hauteur de
/// son affiche. `(gauche, haut)`. `card` et `page` : `(gauche, haut, largeur, hauteur)` dans la fenêtre ; `bar` :
/// le bas d'une barre accrochée, qu'il ne couvre pas.
pub fn floating_place(
    card: [f32; 4],
    page: [f32; 4],
    (width, height): (f32, f32),
    (gap, bar): (f32, Option<f32>),
) -> (f32, f32) {
    let clamped = |at: f32, low: f32, high: f32| at.clamp(low, high.max(low)).round();
    let stride = card[2] + gap;
    let columns = ((width + gap) / stride).round();
    let (from, to) = (page[0], page[0] + page[2]);
    let whole = (width - (columns * stride - gap)).abs() < 1.5;
    let fits = |left: &f32| *left >= from - 0.5 && *left + width <= to + 0.5;
    // De combien de colonnes il dépasse à gauche : la moitié, puis de moins en moins loin de sa carte.
    let half = ((columns - 1.0) / 2.0).floor();
    let mut shifts: Vec<f32> = (0..columns.max(1.0) as usize).map(|shift| shift as f32).collect();
    shifts.sort_by(|a, b| (a - half).abs().total_cmp(&(b - half).abs()));
    let left = shifts
        .into_iter()
        .map(|shift| card[0] - shift * stride)
        .find(fits)
        .filter(|_| whole)
        .unwrap_or_else(|| clamped(card[0] + (card[2] - width) / 2.0, from + EDGE, to - width - EDGE));
    let top = bar.unwrap_or(page[1]);
    (left, clamped(card[1], top, page[1] + page[3] - height))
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

    /// La grille d'une fenêtre de 1440 : la page commence à 226, sept affiches de 150 tous les 164.
    const PAGE: [f32; 4] = [226.0, 0.0, 1206.0, 900.0];
    const GRID: (f32, Option<f32>) = (14.0, None);

    #[test]
    fn a_floating_preview_covers_whole_columns_at_the_height_of_its_poster() {
        let size = floating_size(1206.0, (150.0, 225.0), 14.0);
        // Trois colonnes, un peu plus large que 16:9.
        assert_eq!(size, (478.0, 225.0));
        // Au milieu de la ligne : une colonne de chaque côté, à la hauteur de l'affiche.
        let middle = [260.0 + 164.0 * 3.0, 300.0, 150.0, 225.0];
        assert_eq!(floating_place(middle, PAGE, size, GRID), (260.0 + 164.0 * 2.0, 300.0));
    }

    #[test]
    fn at_an_edge_it_keeps_its_card_under_it_and_stays_in_the_page() {
        let size = floating_size(1206.0, (150.0, 225.0), 14.0);
        let first = [260.0, 300.0, 150.0, 225.0];
        assert_eq!(floating_place(first, PAGE, size, GRID).0, 260.0);
        let last = [260.0 + 164.0 * 6.0, 300.0, 150.0, 225.0];
        assert_eq!(floating_place(last, PAGE, size, GRID).0, 260.0 + 164.0 * 4.0);
        // Coupée par le bas de la page, puis sous une barre accrochée : ses gestes restent à l'écran.
        assert_eq!(floating_place([260.0, 780.0, 150.0, 225.0], PAGE, size, GRID).1, 675.0);
        let under_a_bar = floating_place([260.0, 80.0, 150.0, 225.0], PAGE, size, (14.0, Some(110.0)));
        assert_eq!(under_a_bar.1, 110.0);
    }

    #[test]
    fn a_page_too_narrow_for_its_columns_still_holds_it() {
        let size = floating_size(420.0, (150.0, 225.0), 14.0);
        assert_eq!(size, (396.0, 225.0));
        let page = [0.0, 0.0, 420.0, 600.0];
        assert_eq!(
            floating_place([135.0, 60.0, 150.0, 225.0], page, size, GRID),
            (12.0, 60.0)
        );
    }
}
