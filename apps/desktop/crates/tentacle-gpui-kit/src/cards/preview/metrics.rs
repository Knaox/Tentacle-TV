//! Les COTES de la mini-carte — `previewSurface.css`, `previewPanel.css` : tout y est écrit en
//! parts de sa largeur (`cqi`), bornées. Les variables posées sur le bandeau se résolvent là où
//! elles servent : son rembourrage contre la largeur de la mini-carte, ce que le bandeau porte
//! contre SA largeur utile (la mini-carte moins ses deux rembourrages).

fn share(width: f32, percent: f32, min: f32, max: f32) -> f32 {
    (width * percent / 100.0).clamp(min, max)
}

/// Les cotes d'une mini-carte de cette largeur.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MiniMetrics {
    /// `--pv-mute` : le rond du son.
    pub mute: f32,
    /// `--pv-edge` : sa marge au coin de la vidéo.
    pub edge: f32,
    /// `--pv-pad-x`, `--pv-pad-top` : le rembourrage du bandeau.
    pub pad_x: f32,
    pub pad_top: f32,
    /// L'écart entre deux rangées du bandeau (`row-gap`).
    pub row_gap: f32,
    /// `--pv-btn`, `--pv-btn-primary`, `--pv-btn-gap`, `--pv-icon`.
    pub button: f32,
    pub primary: f32,
    pub button_gap: f32,
    pub icon: f32,
    /// `--pv-star`, `--pv-logo-h`, `--pv-title`, `--pv-text`.
    pub star: f32,
    pub logo: f32,
    pub title: f32,
    pub text: f32,
    /// La marge sous le plateau, sans l'air.
    pub tray_gap: f32,
    /// La marge au-dessus de la première ligne.
    pub line_top: f32,
    /// La marge entre le titre et les étoiles.
    pub rating_gap: f32,
}

impl MiniMetrics {
    pub fn of(width: f32) -> Self {
        let pad_x = share(width, 4.4, 12.0, 22.0);
        let inner = (width - 2.0 * pad_x).max(0.0);
        Self {
            mute: share(width, 8.2, 28.0, 38.0),
            edge: share(width, 2.6, 8.0, 14.0),
            pad_x,
            pad_top: share(width, 3.2, 10.0, 17.0),
            row_gap: share(width, 1.2, 3.0, 6.0),
            button: share(inner, 8.4, 28.0, 40.0),
            primary: share(inner, 9.4, 32.0, 44.0),
            button_gap: share(inner, 2.1, 6.0, 10.0),
            icon: share(inner, 4.1, 14.0, 19.0),
            star: share(inner, 4.2, 14.0, 20.0),
            logo: share(inner, 7.0, 22.0, 38.0),
            title: share(inner, 4.2, 14.0, 19.0),
            text: (inner * 0.0125 + 7.5).clamp(12.0, 14.5),
            tray_gap: share(inner, 2.2, 5.0, 10.0),
            line_top: share(inner, 1.0, 2.0, 5.0),
            rating_gap: share(inner, 3.0, 10.0, 16.0),
        }
    }

    /// La hauteur d'une ligne de texte du bandeau (`line-height: 1.38`).
    pub fn line_height(&self) -> f32 {
        self.text * 1.38
    }

    /// L'AIR du bandeau (`usePanelAir`) : ce qui reste sous son contenu, réparti au-dessus du
    /// plateau (40 %) et sous lui (30 %). `lines` : le nombre de lignes d'infos (0 à 2).
    pub fn air(&self, panel_height: f32, lines: usize) -> (f32, f32) {
        let title_row = self.logo.max(self.star);
        let mut natural = self.pad_top + self.primary + self.tray_gap + self.row_gap + title_row;
        if lines > 0 {
            natural += self.row_gap + self.line_top + self.line_height();
        }
        if lines > 1 {
            natural += self.row_gap + self.line_height();
        }
        let air = (panel_height - natural - self.pad_top).floor().max(0.0);
        ((air * 0.4).round(), (air * 0.3).round())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_reference_mini_card_gives_the_reference_sizes() {
        // La mini-carte de 415 de la référence (fenêtre de 1440).
        let m = MiniMetrics::of(415.0);
        assert!((m.mute - 34.03).abs() < 0.01);
        assert!((m.edge - 10.79).abs() < 0.01);
        assert!((m.pad_x - 18.26).abs() < 0.01);
        assert!((m.pad_top - 13.28).abs() < 0.01);
        assert!((m.primary - 35.58).abs() < 0.01);
        assert!((m.button_gap - 7.948).abs() < 0.01);
        assert!((m.logo - 26.49).abs() < 0.01);
        assert!((m.star - 15.9).abs() < 0.01);
        // L'air de la référence : 4 au-dessus du plateau, 3 dessous (bandeau de 159, deux lignes).
        assert_eq!(m.air(159.0, 2), (4.0, 3.0));
    }

    #[test]
    fn sizes_stay_within_their_bounds() {
        let small = MiniMetrics::of(200.0);
        assert_eq!((small.mute, small.pad_x, small.button), (28.0, 12.0, 28.0));
        let large = MiniMetrics::of(900.0);
        assert_eq!(
            (large.mute, large.pad_x, large.primary, large.text),
            (38.0, 22.0, 44.0, 14.5)
        );
    }
}
