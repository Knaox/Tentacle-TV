//! LES TEINTES D'UNE IMAGE pour un trait fin (le spectre d'une bibliothèque, le ruban d'un film) : une moyenne
//! d'image est toujours boueuse, chaque couleur se pèse par ce qu'elle a de coloré, puis se relève. PUR.

/// Les couleurs gardées d'une affiche.
pub const TINTS: usize = 16;
/// En dessous, une vignette est noire.
const BLACK: f32 = 4.0;

/// Relève une couleur : assez claire pour se lire dans un trait de six points, un peu plus vive. Près du
/// noir, elle s'éteint vers le gris : relevé tel quel, le bruit d'un fondu au noir sortait en mauve.
pub fn lift(rgb: [f32; 3], light: f32, grain: f32) -> [u8; 3] {
    let top = rgb[0].max(rgb[1]).max(rgb[2]).max(1.0);
    let wanted = (top * light + 26.0).clamp(84.0, 236.0);
    let scale = wanted / top;
    let mean = (rgb[0] + rgb[1] + rgb[2]) / 3.0 * scale;
    let fade = ((top - BLACK) / (24.0 - BLACK)).clamp(0.0, 1.0);
    let vivid = rgb.map(|v| mean + (v * scale - mean) * 1.28 * fade);
    // Éteinte, elle garde sa clarté.
    let kept = if fade < 1.0 {
        wanted / vivid[0].max(vivid[1]).max(vivid[2])
    } else {
        1.0
    };
    vivid.map(|v| (v * kept + grain).round().clamp(1.0, 255.0) as u8)
}

/// La moyenne d'une vignette, pesée par ce qu'elle a de coloré : un visage dans la nuit donne sa
/// couleur, pas la nuit.
pub fn mean(pixels: impl Iterator<Item = [u8; 3]>) -> [u8; 3] {
    let (mut sum, mut total) = ([0.0f32; 3], 0.0f32);
    for [r, g, b] in pixels {
        let (high, low) = (r.max(g).max(b), r.min(g).min(b));
        let weight = 1.0 + f32::from(high - low) / 16.0 + f32::from(high) / 128.0;
        for (slot, value) in sum.iter_mut().zip([r, g, b]) {
            *slot += f32::from(value) * weight;
        }
        total += weight;
    }
    // Jamais du noir absolu : une vignette noire est connue.
    sum.map(|v| (v / total.max(1.0)).round().clamp(1.0, 255.0) as u8)
}

/// Seize couleurs d'une image, quatre par quatre du haut vers le bas, relevées comme celles d'un ruban et
/// entremêlées : deux voisines se distinguent, l'image se reconnaît.
pub fn tints(rgba: &[[u8; 4]], side: usize) -> [[u8; 3]; TINTS] {
    const TURN: [usize; TINTS] = [0, 5, 2, 7, 4, 1, 6, 3, 8, 13, 10, 15, 12, 9, 14, 11];
    std::array::from_fn(|index| {
        let (row, column) = (TURN[index] / 4, TURN[index] % 4);
        let ys = row * side / 4..(row + 1) * side / 4;
        let cells = ys.flat_map(|y| (column * side / 4..(column + 1) * side / 4).map(move |x| y * side + x));
        let color = mean(cells.filter_map(|at| rgba.get(at)).map(|[r, g, b, _]| [*r, *g, *b]));
        lift(color.map(f32::from), if index % 2 == 0 { 1.06 } else { 0.86 }, 0.0)
    })
}
