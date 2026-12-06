//! Un GIF ANIMÉ fabriqué ici (une pastille violet → rose qui fait le tour de l'image) : pour les essais
//! du décodage animé et la démonstration des bulles de Watch Together (menu de débogage), sans réseau ni
//! fichier venu d'ailleurs.
use anyhow::Result;
use image::codecs::gif::{GifEncoder, Repeat};
use image::{Delay, Frame, Rgba, RgbaImage};

/// `frames` trames de `width` × `height`, 60 ms chacune, en boucle.
pub fn sample_gif(frames: u32, width: u32, height: u32) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    {
        let mut encoder = GifEncoder::new_with_speed(&mut bytes, 10);
        encoder.set_repeat(Repeat::Infinite)?;
        let radius = (width.min(height) as f32 / 5.0).max(2.0);
        for index in 0..frames {
            let turn = index as f32 / frames.max(1) as f32 * std::f32::consts::TAU;
            let (cx, cy) = (
                width as f32 / 2.0 + turn.cos() * (width as f32 / 2.0 - radius - 1.0),
                height as f32 / 2.0 + turn.sin() * (height as f32 / 2.0 - radius - 1.0),
            );
            let image = RgbaImage::from_fn(width, height, |x, y| {
                let inside = (x as f32 - cx).hypot(y as f32 - cy) <= radius;
                if inside {
                    // Le dégradé de la marque, selon la place sur le tour.
                    let t = index as f32 / frames.max(1) as f32;
                    Rgba([
                        (124.0 + 112.0 * t) as u8,
                        (58.0 - 10.0 * t) as u8,
                        (237.0 - 84.0 * t) as u8,
                        255,
                    ])
                } else {
                    Rgba([24, 24, 27, 255])
                }
            });
            encoder.encode_frame(Frame::from_parts(image, 0, 0, Delay::from_numer_denom_ms(60, 1)))?;
        }
    }
    Ok(bytes)
}
