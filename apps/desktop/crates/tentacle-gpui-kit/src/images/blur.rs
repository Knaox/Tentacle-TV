//! Les FILTRES d'une image décodée que GPUI n'a pas : `filter: blur()` et `saturate()` de la référence.

/// Le flou d'une image décodée : élargie de trois rayons de transparent de chaque côté, puis floutée
/// en couleurs PRÉMULTIPLIÉES (sans quoi le transparent noir assombrirait la lueur), rendue droite.
pub(super) fn blurred(image: &image::RgbaImage, radius: u32) -> image::RgbaImage {
    let pad = radius * 3;
    let (w, h) = image.dimensions();
    let mut canvas = image::RgbaImage::new(w + pad * 2, h + pad * 2);
    image::imageops::overlay(&mut canvas, image, i64::from(pad), i64::from(pad));
    for pixel in canvas.pixels_mut() {
        let alpha = u16::from(pixel[3]);
        for channel in 0..3 {
            pixel[channel] = (u16::from(pixel[channel]) * alpha / 255) as u8;
        }
    }
    let mut soft = image::imageops::blur(&canvas, radius as f32);
    for pixel in soft.pixels_mut() {
        let alpha = u16::from(pixel[3]);
        for channel in 0..3 {
            // Un pixel entièrement transparent garde ses zéros.
            if let Some(straight) = (u16::from(pixel[channel]) * 255).checked_div(alpha) {
                pixel[channel] = straight.min(255) as u8;
            }
        }
    }
    soft
}

/// `saturate(s)` en place, couleurs droites, par la matrice de `feColorMatrix type="saturate"`
/// (Filter Effects 1), bornée à [0, 255] — sRGB tel quel, comme Chromium. L'alpha ne bouge pas.
pub(super) fn saturate(image: &mut image::RgbaImage, s: f32) {
    let m = [
        [0.213 + 0.787 * s, 0.715 - 0.715 * s, 0.072 - 0.072 * s],
        [0.213 - 0.213 * s, 0.715 + 0.285 * s, 0.072 - 0.072 * s],
        [0.213 - 0.213 * s, 0.715 - 0.715 * s, 0.072 + 0.928 * s],
    ];
    for pixel in image.pixels_mut() {
        let [r, g, b] = [f32::from(pixel[0]), f32::from(pixel[1]), f32::from(pixel[2])];
        for (channel, row) in m.iter().enumerate() {
            pixel[channel] = (row[0] * r + row[1] * g + row[2] * b).round().clamp(0.0, 255.0) as u8;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::saturate;

    #[test]
    fn la_saturation_de_css() {
        let mut image = image::RgbaImage::from_raw(3, 1, vec![128, 128, 128, 255, 200, 100, 50, 255, 10, 20, 30, 0])
            .expect("image");
        saturate(&mut image, 1.7);
        // Un gris reste gris ; une couleur s'écarte du gris (valeurs de la matrice, à l'unité près).
        assert_eq!(&image.as_raw()[0..4], &[128, 128, 128, 255]);
        assert_eq!(&image.as_raw()[4..8], &[255, 88, 3, 255]);
        assert_eq!(image.as_raw()[11], 0, "l'alpha ne bouge pas");
        let mut same = image.clone();
        saturate(&mut same, 1.0);
        assert_eq!(same, image, "saturate(1) ne change rien");
    }
}
