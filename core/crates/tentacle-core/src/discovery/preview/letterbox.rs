//! Le LETTERBOX incrusté d'une bande-annonce — portage de `previewLetterbox.ts`
//! (`apps/web/src/trailerPreview/`, jumeau dans l'extension de demandes sous CEF) : beaucoup sont
//! tournées en 2,39:1 et livrées en 16:9 avec deux bandes noires DANS l'image ; posées dans la
//! mini-carte, elles font une bande noire en haut et un trou au-dessus du bandeau. On les mesure
//! UNE fois, sur la première image réduite à quelques dizaines de pixels, et la vidéo se rogne
//! par une échelle — jamais à chaque image.
//!
//! Prudente : une bande n'est comptée que PUREMENT noire, des deux côtés à la fois (à un rang
//! près), et le contenu doit toucher les deux bords. Scène sombre, logo sur fond noir, image
//! entièrement noire, format plus large que 2,39:1 : rien au-delà du 2,39:1, et dans le doute,
//! rien du tout.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Une image réduite : des pixels à quatre octets (RGBA ou BGRA : seul le plus haut des trois
/// premiers compte), ligne après ligne.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "DiscoveryLetterboxFrame")]
pub struct LetterboxFrame {
    pub data: Vec<u8>,
    pub width: usize,
    pub height: usize,
}

/// La géométrie : largeur / hauteur de la source, et de la boîte où elle est posée en `cover`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DiscoveryCropGeometry")]
pub struct CropGeometry {
    pub source_aspect: f64,
    pub box_aspect: f64,
}

/// Ce que la règle lit d'une image : la part utile de sa hauteur et l'échelle à poser.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "DiscoveryLetterboxCrop")]
pub struct LetterboxCrop {
    /// `null` : la mesure n'est pas sûre ; 1 : pas de bandes.
    pub share: Option<f64>,
    /// ≥ 1 ; 1 si rien n'est sûr.
    pub scale: f64,
}

/// Une bande de letterbox : chaque pixel au plus à ce niveau — un noir d'encodage, pas une nuit.
const PURE_BLACK: u8 = 16;
/// Un pixel « sombre » : la ligne de passage entre la bande et l'image.
const DARK: f64 = 24.0;
/// Le contenu touche les bords : au moins cette part de pixels non sombres sur ses colonnes extrêmes.
const EDGE_CONTENT_SHARE: f64 = 0.3;
/// Jamais au-delà du 2,39:1 du cinéma.
pub const MAX_CONTENT_ASPECT: f64 = 2.4;

impl LetterboxFrame {
    fn level(&self, x: usize, y: usize) -> u8 {
        let i = (y * self.width + x) * 4;
        self.data[i].max(self.data[i + 1]).max(self.data[i + 2])
    }

    fn pure_black(&self, y: usize) -> bool {
        (0..self.width).all(|x| self.level(x, y) <= PURE_BLACK)
    }

    fn row_mean(&self, y: usize) -> f64 {
        let sum: f64 = (0..self.width).map(|x| f64::from(self.level(x, y))).sum();
        sum / self.width as f64
    }

    /// La part NOIRE de la ligne de passage (0 à 1), lue contre les deux lignes d'image qui
    /// suivent (`inward`) ; une image trop sombre ne dit rien (0).
    fn passage_share(&self, y: usize, inward: isize) -> f64 {
        let row = |step: isize| self.row_mean(y.saturating_add_signed(step * inward));
        let inner = (row(1) + row(2)) / 2.0;
        if inner < 2.0 * DARK {
            return 0.0;
        }
        (1.0 - self.row_mean(y) / inner).clamp(0.0, 1.0)
    }

    /// Le contenu atteint-il les bords gauche et droit de la ligne `y` ?
    fn reaches_edges(&self, y: usize) -> bool {
        let band = ((self.width as f64 / 10.0).round() as usize).max(1);
        let (mut left, mut right) = (0usize, 0usize);
        for x in 0..band {
            if f64::from(self.level(x, y)) > DARK {
                left += 1;
            }
            if f64::from(self.level(self.width - 1 - x, y)) > DARK {
                right += 1;
            }
        }
        left as f64 / band as f64 >= EDGE_CONTENT_SHARE && right as f64 / band as f64 >= EDGE_CONTENT_SHARE
    }
}

/// La part de la hauteur de la source que l'image occupe vraiment (1 : pas de bandes) ; `None`
/// si la mesure n'est pas sûre (`letterboxContentShare`).
pub fn letterbox_content_share(frame: &LetterboxFrame) -> Option<f64> {
    let (width, height) = (frame.width, frame.height);
    if width < 8 || height < 16 || frame.data.len() < width * height * 4 {
        return None;
    }
    let top = (0..height).take_while(|&y| frame.pure_black(y)).count();
    let bottom = (0..height).take_while(|&y| frame.pure_black(height - 1 - y)).count();
    if top == 0 && bottom == 0 {
        return Some(1.0);
    }
    // Une bande d'un seul côté, ou presque toute l'image noire : une scène sombre, pas un letterbox.
    if top == 0 || bottom == 0 || top + bottom + 6 >= height {
        return None;
    }
    // Au pixel près : la ligne de passage compte pour sa part noire.
    let top_bars = top as f64 + frame.passage_share(top, 1);
    let bottom_bars = bottom as f64 + frame.passage_share(height - 1 - bottom, -1);
    // Deux bandes inégales : une scène sombre d'un côté, pas un letterbox.
    if (top_bars - bottom_bars).abs() > 1.5 {
        return None;
    }
    // Le contenu doit toucher les deux bords sur une bonne part de ses lignes.
    let (first, last) = (top + 1, height as isize - 2 - bottom as isize);
    if last < first as isize {
        return None;
    }
    let last = last as usize;
    let reaching = (first..=last).filter(|&y| frame.reaches_edges(y)).count();
    if (reaching as f64) / ((last - first + 1) as f64) < EDGE_CONTENT_SHARE {
        return None;
    }
    Some((height as f64 - 2.0 * top_bars.min(bottom_bars)) / height as f64)
}

/// L'échelle à poser sur la vidéo (≥ 1) pour que son image utile couvre la boîte, comme `cover`
/// le ferait d'une source sans bandes ; 1 si rien n'est sûr. Bornée au 2,39:1
/// (`letterboxCropScale`).
pub fn letterbox_crop_scale(frame: &LetterboxFrame, geometry: CropGeometry) -> f64 {
    let CropGeometry {
        source_aspect,
        box_aspect,
    } = geometry;
    let Some(share) = letterbox_content_share(frame) else {
        return 1.0;
    };
    // `!(x > 0)` du TypeScript : un NaN est refusé comme un nombre négatif.
    let positive = |value: f64| value > 0.0;
    if share >= 1.0 || !positive(source_aspect) || !positive(box_aspect) {
        return 1.0;
    }
    // Au plus 2,39:1 d'image utile : au-delà, on garde des bandes plutôt que de couper l'image.
    let kept = share.max(source_aspect / MAX_CONTENT_ASPECT);
    // `cover` affiche déjà la source plus haute que la boîte quand elle est plus étroite (une 4:3).
    let cover_overflow = (box_aspect / source_aspect).max(1.0);
    let scale = 1.0 / (kept * cover_overflow);
    ((scale * 1000.0).round() / 1000.0).max(1.0)
}

/// Les deux lectures d'une image (la porte, `previewLetterbox`).
pub fn letterbox_crop(frame: &LetterboxFrame, geometry: CropGeometry) -> LetterboxCrop {
    LetterboxCrop {
        share: letterbox_content_share(frame),
        scale: letterbox_crop_scale(frame, geometry),
    }
}
