//! L'AFFICHE ADOUCIE, derrière elle-même : le fond d'un film sans décor. Tirée de l'image déjà décodée — réduite à une
//! soixantaine de points, deux passages d'une moyenne glissante —, elle ne demande rien à personne et se calcule en
//! moins d'une milliseconde ; agrandie à la fenêtre, il n'en reste que ses couleurs et sa lumière.

use std::sync::Arc;

use gpui::{App, Pixels, RenderImage, Size};
use tentacle_gpui_kit::images;

const WIDTH: usize = 64;
/// Les points lus par case, dans chaque sens.
const TAPS: usize = 5;
const RADIUS: usize = 4;

/// Des pixels BGRA de `width` × `height`, réduits à la taille `out` en couvrant ses proportions.
fn reduced(bytes: &[u8], (width, height): (usize, usize), out: (usize, usize)) -> Vec<f32> {
    let scale = (width as f32 / out.0 as f32).min(height as f32 / out.1 as f32);
    let (left, top) = (
        (width as f32 - out.0 as f32 * scale) / 2.0,
        (height as f32 - out.1 as f32 * scale) / 2.0,
    );
    let mut cells = vec![0.0; out.0 * out.1 * 3];
    for (at, cell) in cells.as_chunks_mut::<3>().0.iter_mut().enumerate() {
        let (x, y) = ((at % out.0) as f32, (at / out.0) as f32);
        for tap in 0..TAPS * TAPS {
            let share = |n: usize| (n as f32 + 0.5) / TAPS as f32;
            let px = (left + (x + share(tap % TAPS)) * scale) as usize;
            let py = (top + (y + share(tap / TAPS)) * scale) as usize;
            let from = (py.min(height - 1) * width + px.min(width - 1)) * 4;
            for (sum, value) in cell.iter_mut().zip(&bytes[from..from + 3]) {
                *sum += f32::from(*value) / (TAPS * TAPS) as f32;
            }
        }
    }
    cells
}

/// La moyenne glissante d'une ligne ou d'une colonne : `step`, l'écart entre deux cases ; les bords se répètent.
fn smoothed(cells: &[f32], (across, along): (usize, usize), (across_step, step): (usize, usize)) -> Vec<f32> {
    let mut out = vec![0.0; cells.len()];
    let span = (RADIUS * 2 + 1) as f32;
    for line in 0..across {
        for at in 0..along {
            for channel in 0..3 {
                let sum: f32 = (0..=RADIUS * 2)
                    .map(|n| (at + n).saturating_sub(RADIUS).min(along - 1))
                    .map(|near| cells[(line * across_step + near * step) * 3 + channel])
                    .sum();
                out[(line * across_step + at * step) * 3 + channel] = sum / span;
            }
        }
    }
    out
}

fn softened(bytes: &[u8], size: (usize, usize), aspect: f32) -> Option<(u32, u32, Vec<u8>)> {
    if size.0 == 0 || size.1 == 0 || bytes.len() < size.0 * size.1 * 4 || !aspect.is_finite() || aspect <= 0.0 {
        return None;
    }
    let out = (WIDTH, ((WIDTH as f32 / aspect).round() as usize).clamp(8, WIDTH * 4));
    let mut cells = reduced(bytes, size, out);
    for _ in 0..2 {
        cells = smoothed(&cells, (out.1, out.0), (out.0, 1));
        cells = smoothed(&cells, (out.0, out.1), (1, out.0));
    }
    let pixels = cells
        .as_chunks::<3>()
        .0
        .iter()
        .flat_map(|cell| [cell[0] as u8, cell[1] as u8, cell[2] as u8, 255])
        .collect();
    Some((out.0 as u32, out.1 as u32, pixels))
}

/// L'image adoucie, aux proportions de la fenêtre. À rendre par `give_back`.
pub fn soften(image: &RenderImage, area: Size<Pixels>) -> Option<Arc<RenderImage>> {
    let size = image.size(0);
    let (width, height, pixels) = softened(
        image.as_bytes(0)?,
        (size.width.0.max(0) as usize, size.height.0.max(0) as usize),
        area.width / area.height,
    )?;
    images::render_image_from_bgra(width, height, pixels)
}

/// Une image faite ici ne vit dans aucun cache : sa texture se rend quand elle ne sert plus.
pub fn give_back(image: Option<Arc<RenderImage>>, cx: &mut App) {
    if let Some(image) = image {
        cx.defer(move |cx| cx.drop_image(image, None));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_colour_stays_itself_and_an_edge_becomes_a_slope() {
        let flat: Vec<u8> = [30, 60, 90, 255].repeat(300 * 450);
        let (width, height, pixels) = softened(&flat, (300, 450), 1.6).unwrap();
        assert_eq!((width, height, pixels.len()), (64, 40, 64 * 40 * 4));
        let near = |a: u8, b: u8| a.abs_diff(b) <= 1;
        assert!(
            pixels
                .as_chunks::<4>()
                .0
                .iter()
                .all(|p| near(p[0], 30) && near(p[1], 60) && near(p[2], 90))
        );
        let split: Vec<u8> = (0..450)
            .flat_map(|_| (0..300).flat_map(|x| [if x < 150 { 0 } else { 200 }, 0, 0, 255]))
            .collect();
        let (.., pixels) = softened(&split, (300, 450), 1.6).unwrap();
        let row: Vec<u8> = pixels[..64 * 4].as_chunks::<4>().0.iter().map(|p| p[0]).collect();
        assert!(row.windows(2).all(|two| two[0] <= two[1]));
        assert!(row.windows(2).all(|two| two[1] - two[0] < 30), "aucune arête : {row:?}");
    }

    #[test]
    fn an_empty_image_gives_nothing() {
        assert!(softened(&[], (0, 0), 1.6).is_none());
        assert!(softened(&[0; 8], (10, 10), 1.6).is_none());
    }
}
