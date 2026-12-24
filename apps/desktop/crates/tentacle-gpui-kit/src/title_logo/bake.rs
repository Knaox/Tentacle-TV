//! TIRER un logo : rogné à son cadre utile, à la taille exacte de l'écran, son encre refaite s'il se perd, et
//! ses deux halos. L'un, à la couleur du fond, tient une encre lisible sur une image qui l'est moins ;
//! l'autre, à la couleur du texte, n'éclaire que ce qui se perdrait. Jamais une plaque. PUR, hors de
//! l'interface : au rendu, il ne reste qu'une image à poser.
use gpui::Rgba;
use image::{RgbaImage, imageops};

use super::read::{Read, lost};

/// Les halos se calculent à cette part de la taille : un flou n'a pas besoin de plus.
const COARSE: u32 = 4;
/// Ce qu'un halo déborde du logo, et son flou, en parts de la hauteur du logo ; bornés en points.
const REACH: f32 = 0.2;
const REACH_POINTS: (f32, f32) = (6.0, 30.0);
/// L'ombre sous une encre lisible ; la lueur sous une encre qui se perd.
const SHADE: f32 = 0.5;
const GLOW: f32 = 0.78;
/// Une encre perdue ne s'éclaire que si nulle autre ne la borde (l'ombre portée d'un titre blanc, non).
const COMPANY: f32 = 0.1;
/// En deçà de cette part de l'encre, on n'éclaire rien.
const NOTABLE: f32 = 0.05;

/// Un logo tiré : ses pixels BGRA droits, et ce que ses halos débordent de chaque côté.
pub struct Print {
    pub width: u32,
    pub height: u32,
    pub reach: u32,
    pub bgra: Vec<u8>,
}

/// Une couche d'opacités, en gros grain.
struct Mask {
    width: usize,
    height: usize,
    values: Vec<f32>,
}

impl Mask {
    fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            values: vec![0.0; width * height],
        }
    }

    /// Trois moyennes glissantes valent un flou gaussien.
    fn blurred(&self, radius: usize) -> Self {
        let mut out = Self {
            width: self.width,
            height: self.height,
            values: self.values.clone(),
        };
        for _ in 0..3 {
            out.slide(radius, true);
            out.slide(radius, false);
        }
        out
    }

    fn slide(&mut self, radius: usize, across: bool) {
        let (lines, length) = if across {
            (self.height, self.width)
        } else {
            (self.width, self.height)
        };
        let window = (2 * radius + 1) as f32;
        let mut line = vec![0.0f32; length];
        for index in 0..lines {
            let at = |i: usize| {
                if across {
                    index * self.width + i
                } else {
                    i * self.width + index
                }
            };
            (0..length).for_each(|i| line[i] = self.values[at(i)]);
            let mut sum: f32 = line.iter().take(radius).sum();
            for i in 0..length {
                sum += line.get(i + radius).copied().unwrap_or(0.0);
                self.values[at(i)] = (sum / window).max(0.0);
                if i >= radius {
                    sum -= line[i - radius];
                }
            }
        }
    }

    /// La valeur en un point du grand format, fondue entre ses cases.
    fn at(&self, x: f32, y: f32) -> f32 {
        let axis = |v: f32, count: usize| {
            let v = (v - 0.5).clamp(0.0, count as f32 - 1.0);
            let low = v as usize;
            (low, (low + 1).min(count - 1), v - low as f32)
        };
        let ((l, r, dx), (t, b, dy)) = (axis(x, self.width), axis(y, self.height));
        let value = |x: usize, y: usize| self.values[y * self.width + x];
        let high = value(l, t) * (1.0 - dx) + value(r, t) * dx;
        let low = value(l, b) * (1.0 - dx) + value(r, b) * dx;
        high * (1.0 - dy) + low * dy
    }

    fn sum(&self) -> f32 {
        self.values.iter().sum()
    }
}

/// Multiplie les couleurs par leur opacité : une réduction ne tire plus la couleur du vide dans les bords.
fn premultiplied(logo: &RgbaImage, read: &Read, ink: Rgba) -> RgbaImage {
    let [left, top, wide, tall] = read.frame;
    let mut out = imageops::crop_imm(logo, left, top, wide, tall).to_image();
    let paint = [ink.r, ink.g, ink.b].map(|c| c * 255.0);
    for pixel in out.pixels_mut() {
        let a = f32::from(pixel[3]) / 255.0;
        for c in 0..3 {
            let value = if read.repaint { paint[c] } else { f32::from(pixel[c]) };
            pixel[c] = (value * a).round() as u8;
        }
    }
    out
}

/// L'encre lisible et l'encre perdue, en gros grain, dans un cadre élargi de `reach`.
fn masks(logo: &RgbaImage, reach: u32, ground: Rgba) -> (Mask, Mask) {
    let (width, height) = logo.dimensions();
    let size = |v: u32| ((v + 2 * reach).div_ceil(COARSE)) as usize;
    let (mut seen, mut dim) = (
        Mask::new(size(width), size(height)),
        Mask::new(size(width), size(height)),
    );
    let cell = 1.0 / (COARSE * COARSE) as f32;
    for (x, y, pixel) in logo.enumerate_pixels() {
        if pixel[3] == 0 {
            continue;
        }
        let a = f32::from(pixel[3]);
        let straight = [0, 1, 2].map(|c| (f32::from(pixel[c]) * 255.0 / a).min(255.0) as u8);
        let mask = if lost(&straight, ground) { &mut dim } else { &mut seen };
        let at = ((y + reach) / COARSE) as usize * mask.width + ((x + reach) / COARSE) as usize;
        mask.values[at] += a / 255.0 * cell;
    }
    (seen, dim)
}

/// Le logo à `width` × `height` pixels d'écran, `scale` pixels par point ; `ground` : le fond du lieu, `ink` :
/// son texte.
pub fn print(
    logo: &RgbaImage,
    read: &Read,
    (width, height): (u32, u32),
    scale: f32,
    (ground, ink): (Rgba, Rgba),
) -> Print {
    let (width, height) = (width.max(1), height.max(1));
    let flat = premultiplied(logo, read, ink);
    let flat = imageops::resize(&flat, width, height, imageops::FilterType::CatmullRom);
    let (least, most) = REACH_POINTS;
    let reach = (height as f32 * REACH).clamp(least * scale, most * scale).round() as u32;
    let (seen, mut dim) = masks(&flat, reach, ground);
    // Trois passes d'un rayon `r` étalent à trois fois `r` : le halo finit dans son cadre.
    let radius = (reach / COARSE / 3).max(1) as usize;
    let near = seen.blurred(radius);
    for (value, company) in dim.values.iter_mut().zip(&near.values) {
        if *company > COMPANY {
            *value = 0.0;
        }
    }
    let lights = dim.sum() >= NOTABLE * (dim.sum() + seen.sum()).max(f32::EPSILON);
    let glow = lights.then(|| (dim.blurred(radius), dim.blurred((radius / 3).max(1))));
    let (full_width, full_height) = (width + 2 * reach, height + 2 * reach);
    let mut bgra = Vec::with_capacity((full_width * full_height * 4) as usize);
    let channels = |color: Rgba| [color.b, color.g, color.r];
    let (ground, ink) = (channels(ground), channels(ink));
    for y in 0..full_height {
        for x in 0..full_width {
            let at = |mask: &Mask| mask.at((x as f32 + 0.5) / COARSE as f32, (y as f32 + 0.5) / COARSE as f32);
            // Du dessous au dessus, couleurs prémultipliées : l'ombre, la lueur, le logo.
            let shade = (at(&near) * 1.5).min(1.0) * SHADE;
            let light = glow
                .as_ref()
                .map_or(0.0, |(wide, tight)| (at(wide) * 1.7 + at(tight) * 0.5).min(1.0) * GLOW);
            let mut out = [ground[0] * shade, ground[1] * shade, ground[2] * shade, shade];
            for c in 0..3 {
                out[c] = ink[c] * light + out[c] * (1.0 - light);
            }
            out[3] = light + out[3] * (1.0 - light);
            let inside = (x.wrapping_sub(reach) < width && y.wrapping_sub(reach) < height)
                .then(|| flat.get_pixel(x - reach, y - reach));
            if let Some(pixel) = inside {
                let a = f32::from(pixel[3]) / 255.0;
                for c in 0..3 {
                    out[c] = f32::from(pixel[2 - c]) / 255.0 + out[c] * (1.0 - a);
                }
                out[3] = a + out[3] * (1.0 - a);
            }
            let a = out[3].max(f32::EPSILON);
            bgra.extend(
                [out[0] / a, out[1] / a, out[2] / a, out[3]].map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8),
            );
        }
    }
    Print {
        width: full_width,
        height: full_height,
        reach,
        bgra,
    }
}

#[cfg(test)]
mod tests {
    use super::super::read::read;
    use super::*;
    use image::Rgba as Pixel;

    const DARK: Rgba = Rgba {
        r: 0.06,
        g: 0.04,
        b: 0.08,
        a: 1.0,
    };
    const WHITE: Rgba = Rgba {
        r: 0.97,
        g: 0.95,
        b: 0.98,
        a: 1.0,
    };

    /// Deux barres, l'une à côté de l'autre, dans une marge.
    fn pair(first: [u8; 3], second: [u8; 3]) -> RgbaImage {
        RgbaImage::from_fn(400, 120, |x, y| {
            let row = (10..110).contains(&y);
            Pixel(match x {
                10..=150 if row => [first[0], first[1], first[2], 255],
                250..=390 if row => [second[0], second[1], second[2], 255],
                _ => [0; 4],
            })
        })
    }

    fn pixel(print: &Print, x: u32, y: u32) -> [u8; 4] {
        let at = ((y * print.width + x) * 4) as usize;
        [
            print.bgra[at],
            print.bgra[at + 1],
            print.bgra[at + 2],
            print.bgra[at + 3],
        ]
    }

    fn printed(first: [u8; 3], second: [u8; 3]) -> Print {
        let logo = pair(first, second);
        let read = read(&logo, DARK).expect("lu");
        print(&logo, &read, (381, 100), 2.0, (DARK, WHITE))
    }

    #[test]
    fn a_black_logo_turns_to_the_ink_of_the_place() {
        let print = printed([5, 5, 5], [5, 5, 5]);
        let [b, g, r, a] = pixel(&print, print.reach + 60, print.reach + 50);
        assert!(a == 255 && r > 240 && g > 235 && b > 240);
    }

    #[test]
    fn only_the_ink_that_would_be_lost_is_lit() {
        let print = printed([5, 5, 60], [240, 60, 40]);
        let beside = |x: u32| pixel(&print, print.reach + x, print.reach - 4);
        // Le bleu nuit garde sa couleur, une lueur claire autour ; le rouge n'a que son ombre.
        assert_eq!(pixel(&print, print.reach + 60, print.reach + 50)[0], 60);
        let (dark, bright) = (beside(60), beside(320));
        assert!(dark[1] > 200 && dark[3] > 90, "{dark:?}");
        assert!(bright[1] < 60, "{bright:?}");
    }

    #[test]
    fn the_halo_ends_inside_its_frame() {
        let print = printed([5, 5, 60], [240, 60, 40]);
        for x in 0..print.width {
            assert!(pixel(&print, x, 0)[3] < 6 && pixel(&print, x, print.height - 1)[3] < 6);
        }
        assert_eq!(print.bgra.len(), (print.width * print.height * 4) as usize);
    }
}
