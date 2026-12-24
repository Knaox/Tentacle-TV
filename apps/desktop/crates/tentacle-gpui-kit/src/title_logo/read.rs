//! LIRE un logo : son cadre utile, son encre, et ce qui s'en perdrait sur ce fond. PUR, hors de l'interface.
use gpui::Rgba;
use image::RgbaImage;

use super::place::Shape;
use crate::theme::oklch::{contrast, luminance};

/// Au-dessous, un pixel est du vide (une ombre portée qui finit).
const INK: u8 = 28;
/// Un cadre plein d'un bord à l'autre n'est pas un logo : c'est une plaque.
const PLATE: f32 = 0.97;
/// Une seule couleur : l'écart de presque tous ses pixels à leur moyenne.
const SAME: f32 = 0.16;
const NEARLY_ALL: f32 = 0.95;
/// Le contraste sous lequel une encre se perd ; et celui sous lequel un logo d'une couleur change d'encre.
const LOST: f32 = 2.4;
const UNSEEN: f32 = 2.0;

/// Ce qu'on sait d'un logo.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Read {
    /// Le cadre utile dans le fichier : gauche, haut, largeur, hauteur.
    pub frame: [u32; 4],
    pub density: f32,
    /// D'une seule couleur, trop proche du fond pour se lire : il prend l'encre du lieu.
    pub repaint: bool,
}

impl Read {
    pub fn shape(&self) -> Shape {
        Shape {
            width: self.frame[2] as f32,
            height: self.frame[3] as f32,
            density: self.density,
        }
    }
}

fn color(pixel: &[u8]) -> Rgba {
    Rgba {
        r: f32::from(pixel[0]) / 255.0,
        g: f32::from(pixel[1]) / 255.0,
        b: f32::from(pixel[2]) / 255.0,
        a: 1.0,
    }
}

/// Cette encre se perd-elle sur ce fond ?
pub(super) fn lost(pixel: &[u8], ground: Rgba) -> bool {
    contrast(color(pixel), ground) < LOST
}

/// Le premier et le dernier rang qui portent de l'encre ; un pixel isolé n'en est pas.
fn span(counts: &[u32], across: u32) -> Option<(u32, u32)> {
    let least = (across / 700).max(2);
    let first = counts.iter().position(|count| *count >= least)?;
    let last = counts.iter().rposition(|count| *count >= least)?;
    Some((first as u32, (last - first) as u32 + 1))
}

/// `None` : rien à montrer (vide), ou une plaque opaque.
pub fn read(logo: &RgbaImage, ground: Rgba) -> Option<Read> {
    let (width, height) = logo.dimensions();
    let (mut columns, mut rows) = (vec![0u32; width as usize], vec![0u32; height as usize]);
    for (x, y, pixel) in logo.enumerate_pixels() {
        if pixel[3] >= INK {
            columns[x as usize] += 1;
            rows[y as usize] += 1;
        }
    }
    let ((left, wide), (top, tall)) = (span(&columns, height)?, span(&rows, width)?);
    let (mut ink, mut count, mut sum) = (0.0f64, 0u32, [0.0f64; 3]);
    let inside = || {
        (top..top + tall)
            .flat_map(move |y| (left..left + wide).map(move |x| (x, y)))
            .map(|(x, y)| logo.get_pixel(x, y))
    };
    for pixel in inside() {
        ink += f64::from(pixel[3]) / 255.0;
        if pixel[3] >= 160 {
            count += 1;
            (0..3).for_each(|c| sum[c] += f64::from(pixel[c]));
        }
    }
    let density = (ink / (f64::from(wide) * f64::from(tall))) as f32;
    if density > PLATE {
        return None;
    }
    let mean = sum.map(|c| (c / f64::from(count.max(1))) as f32 / 255.0);
    let far = |pixel: &image::Rgba<u8>| (0..3).any(|c| (f32::from(pixel[c]) / 255.0 - mean[c]).abs() > SAME);
    let odd = inside().filter(|pixel| pixel[3] >= 160 && far(pixel)).count() as f32;
    let plain = count > 0 && odd <= (1.0 - NEARLY_ALL) * count as f32;
    let [r, g, b] = mean;
    let unseen = contrast(Rgba { r, g, b, a: 1.0 }, ground) < UNSEEN;
    Some(Read {
        frame: [left, top, wide, tall],
        density,
        repaint: plain && unseen,
    })
}

/// Le fond est-il clair ? (Une fiche sans image, en thème clair.)
pub fn is_light(ground: Rgba) -> bool {
    luminance(ground) > 0.18
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba as Pixel;

    const DARK: Rgba = Rgba {
        r: 0.06,
        g: 0.04,
        b: 0.08,
        a: 1.0,
    };

    /// Une barre de cette couleur dans un grand vide.
    fn bar(color: [u8; 4], empty: u32) -> RgbaImage {
        RgbaImage::from_fn(300 + 2 * empty, 100 + 2 * empty, |x, y| {
            let inside = (empty..empty + 300).contains(&x) && (empty..empty + 100).contains(&y);
            Pixel(if inside && (x / 10 + y / 10) % 3 != 0 {
                color
            } else {
                [0; 4]
            })
        })
    }

    #[test]
    fn its_empty_margins_do_not_count() {
        for empty in [0, 40, 400] {
            let read = read(&bar([255; 4], empty), DARK).expect("lu");
            assert_eq!(read.frame[2..], [300, 100], "{empty}");
            assert_eq!(read.frame[..2], [empty, empty]);
        }
        // Une poussière dans la marge n'agrandit pas le cadre.
        let mut dusty = bar([255; 4], 200);
        dusty.put_pixel(3, 3, Pixel([255; 4]));
        assert_eq!(read(&dusty, DARK).map(|read| read.frame[2]), Some(300));
    }

    #[test]
    fn a_black_logo_of_one_color_takes_the_ink_of_the_place() {
        assert!(read(&bar([8, 8, 10, 255], 20), DARK).is_some_and(|read| read.repaint));
        assert!(read(&bar([250, 250, 250, 255], 20), DARK).is_some_and(|read| !read.repaint));
        // Sur une page claire, c'est le blanc qui se perd.
        let page = Rgba {
            r: 0.95,
            g: 0.93,
            b: 0.9,
            a: 1.0,
        };
        assert!(read(&bar([250, 250, 250, 255], 20), page).is_some_and(|read| read.repaint));
        // Deux couleurs : il garde les siennes.
        let mut two = bar([8, 8, 10, 255], 20);
        for (x, _, pixel) in two.enumerate_pixels_mut() {
            if x < 120 && pixel[3] > 0 {
                *pixel = Pixel([220, 30, 30, 255]);
            }
        }
        assert!(read(&two, DARK).is_some_and(|read| !read.repaint));
    }

    #[test]
    fn an_empty_file_and_a_plate_are_not_logos() {
        assert_eq!(read(&RgbaImage::new(200, 80), DARK), None);
        assert_eq!(
            read(&RgbaImage::from_pixel(200, 80, Pixel([200, 0, 0, 255])), DARK),
            None
        );
    }
}
