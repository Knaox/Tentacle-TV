//! Le ROGNAGE des bandes noires incrustées d'une bande-annonce (2,39:1 livrée en 16:9) — la
//! règle du moteur (`discovery::preview::letterbox`, en parité avec `previewLetterbox.ts`), lue
//! sur la PREMIÈRE image d'une source réduite à 64 × 144 comme le web (`previewFrameCrop.ts`).
//! L'échelle trouvée devient le `video-zoom` de mpv : les images suivantes sont rognées. Une fois
//! par source, jamais à chaque image.
use tentacle_core::discovery::preview::letterbox::{CropGeometry, LetterboxFrame, letterbox_crop_scale};

const SAMPLE_WIDTH: usize = 64;
const SAMPLE_HEIGHT: usize = 144;

/// L'image réduite (moyenne de chaque case) d'une image à quatre octets `width × height`.
fn sample(pixels: &[u8], width: usize, height: usize) -> Option<LetterboxFrame> {
    if width < SAMPLE_WIDTH || height < SAMPLE_HEIGHT || pixels.len() < width * height * 4 {
        return None;
    }
    let mut data = Vec::with_capacity(SAMPLE_WIDTH * SAMPLE_HEIGHT * 4);
    for ty in 0..SAMPLE_HEIGHT {
        let (y0, y1) = (ty * height / SAMPLE_HEIGHT, (ty + 1) * height / SAMPLE_HEIGHT);
        for tx in 0..SAMPLE_WIDTH {
            let (x0, x1) = (tx * width / SAMPLE_WIDTH, (tx + 1) * width / SAMPLE_WIDTH);
            let mut sum = [0u32; 3];
            for y in y0..y1 {
                let row = &pixels[(y * width + x0) * 4..(y * width + x1) * 4];
                for px in row.as_chunks::<4>().0 {
                    for (total, value) in sum.iter_mut().zip(px) {
                        *total += u32::from(*value);
                    }
                }
            }
            let count = ((y1 - y0) * (x1 - x0)).max(1) as u32;
            data.extend(sum.iter().map(|total| (total / count) as u8));
            data.push(255);
        }
    }
    Some(LetterboxFrame {
        data,
        width: SAMPLE_WIDTH,
        height: SAMPLE_HEIGHT,
    })
}

/// L'échelle de rognage (≥ 1) de cette image, rendue en `cover` dans sa boîte : ce qu'on voit
/// EST la source dans la boîte (même rapport), seules ses bandes noires restent à mesurer.
pub(super) fn crop_of(pixels: &[u8], width: u32, height: u32) -> f64 {
    let (width, height) = (width as usize, height as usize);
    sample(pixels, width, height).map_or(1.0, |frame| {
        let aspect = width as f64 / height as f64;
        letterbox_crop_scale(
            &frame,
            CropGeometry {
                source_aspect: aspect,
                box_aspect: aspect,
            },
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Une image BGRA de la taille du cadre d'une mini-carte, avec ou sans bandes noires.
    fn frame(width: usize, height: usize, bars: usize) -> Vec<u8> {
        let mut pixels = Vec::with_capacity(width * height * 4);
        for y in 0..height {
            for x in 0..width {
                let level = if y < bars || y >= height - bars {
                    0
                } else {
                    60 + ((x / 7 + y / 5) % 140) as u8
                };
                pixels.extend_from_slice(&[level, level / 2, level, 255]);
            }
        }
        pixels
    }

    #[test]
    fn a_wide_film_in_a_16_9_frame_is_cropped_to_its_picture() {
        // 2,39:1 dans 824 × 464 : des bandes de 59 lignes en haut et en bas.
        let scale = crop_of(&frame(824, 464, 59), 824, 464);
        assert!((scale - 1.343).abs() < 0.02, "{scale}");
    }

    #[test]
    fn a_frame_without_bars_or_too_small_is_left_alone() {
        assert_eq!(crop_of(&frame(824, 464, 0), 824, 464), 1.0);
        assert_eq!(crop_of(&frame(40, 30, 4), 40, 30), 1.0);
        assert_eq!(crop_of(&[], 824, 464), 1.0);
    }
}
