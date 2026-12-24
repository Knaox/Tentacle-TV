//! LES COULEURS D'UN RUBAN, leur part PURE : deux cents colonnes, dans l'ordre du film.
//!
//! - D'après LE FILM (`from_reel`) : une couleur par vignette de ses planches, dans l'ordre.
//! - À défaut, d'après SON IMAGE (`from_picture`) : ses couleurs, tirées et mêlées toujours de la
//!   même façon pour un même titre (la graine est l'empreinte de l'image).
//!
//! Dans les deux cas chaque colonne est relevée (`lift`) : une moyenne d'image est toujours boueuse.

/// Les colonnes d'un ruban.
pub const COLUMNS: usize = 200;
/// La MATIÈRE d'une image : quelques rangées de ses couleurs.
pub const ROWS: usize = 4;
pub const ACROSS: usize = 16;
pub type Matter = [[u8; 3]; ROWS * ACROSS];

/// Les couleurs d'un ruban, de gauche à droite.
pub type Strip = [[u8; 3]; COLUMNS];

/// Une vignette encore inconnue.
pub const UNKNOWN: [u8; 3] = [0, 0, 0];

/// En dessous, une vignette est noire.
const BLACK: f32 = 4.0;

/// La vignette est-elle d'un noir absolu : une case de REMPLISSAGE, au bout de la dernière planche ?
pub fn is_filler(rgb: [u8; 3]) -> bool {
    rgb.iter().all(|v| *v <= 2)
}

/// Un tirage reproductible (le générateur de la maquette).
struct Dice(u32);

impl Dice {
    fn new(seed: u64) -> Self {
        Self((seed ^ (seed >> 32)) as u32)
    }

    fn roll(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        self.0 as f32 / 4_294_967_296.0
    }
}

/// Relève une couleur : assez claire pour se lire dans un trait de six points, un peu plus vive. Près du
/// noir, elle s'éteint vers le gris : relevé tel quel, le bruit d'un fondu au noir sortait en mauve.
fn lift(rgb: [f32; 3], light: f32, grain: f32) -> [u8; 3] {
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
    // Jamais `UNKNOWN` : une vignette noire est connue.
    sum.map(|v| (v / total.max(1.0)).round().clamp(1.0, 255.0) as u8)
}

/// La matière d'une image réduite à `side` × `side` (RGBA).
pub fn matter(rgba: &[[u8; 4]], side: usize) -> Matter {
    let mut out = [UNKNOWN; ROWS * ACROSS];
    for (index, slot) in out.iter_mut().enumerate() {
        let (row, column) = (index / ACROSS, index % ACROSS);
        let ys = row * side / ROWS..(row + 1) * side / ROWS;
        let cells = ys.flat_map(|y| (column * side / ACROSS..(column + 1) * side / ACROSS).map(move |x| y * side + x));
        *slot = mean(cells.filter_map(|at| rgba.get(at)).map(|[r, g, b, _]| [*r, *g, *b]));
    }
    out
}

/// Seize couleurs d'une image, quatre par quatre du haut vers le bas, relevées comme celles d'un ruban et
/// entremêlées : deux voisines se distinguent, l'image se reconnaît.
pub fn tints(rgba: &[[u8; 4]], side: usize) -> [[u8; 3]; 16] {
    const TURN: [usize; 16] = [0, 5, 2, 7, 4, 1, 6, 3, 8, 13, 10, 15, 12, 9, 14, 11];
    std::array::from_fn(|index| {
        let (row, column) = (TURN[index] / 4, TURN[index] % 4);
        let ys = row * side / 4..(row + 1) * side / 4;
        let cells = ys.flat_map(|y| (column * side / 4..(column + 1) * side / 4).map(move |x| y * side + x));
        let color = mean(cells.filter_map(|at| rgba.get(at)).map(|[r, g, b, _]| [*r, *g, *b]));
        lift(color.map(f32::from), if index % 2 == 0 { 1.06 } else { 0.86 }, 0.0)
    })
}

/// Un ruban d'après l'image du titre (`strip` de la maquette).
pub fn from_picture(matter: &Matter, seed: u64) -> Strip {
    let mut dice = Dice::new(seed);
    let mut out = [UNKNOWN; COLUMNS];
    let mut x = 0;
    while x < COLUMNS {
        // Le haut de l'image au début du film, le bas à la fin, avec du jeu.
        let row = (x as f32 / COLUMNS as f32 * ROWS as f32 + dice.roll() * 1.3) as usize;
        let band = &matter[row.min(ROWS - 1) * ACROSS..][..ACROSS];
        let length = 3 + (dice.roll() * 15.0) as usize;
        let first = (dice.roll() * ACROSS as f32) as usize;
        let light = 0.74 + dice.roll() * 0.5;
        for step in 0..length {
            let Some(slot) = out.get_mut(x) else { break };
            *slot = lift(
                band[(first + step / 2) % ACROSS].map(f32::from),
                light,
                (dice.roll() - 0.5) * 9.0,
            );
            x += 1;
        }
    }
    out
}

/// Un ruban d'après le film : `frames` est la couleur de chacune de ses vignettes. Ce qui manque
/// encore vient de `rest` (le ruban de l'image), assourdi : on voit ce qui est du film.
pub fn from_reel(frames: &[[u8; 3]], rest: Option<&Strip>) -> Strip {
    std::array::from_fn(|column| {
        let from = column * frames.len() / COLUMNS;
        let to = ((column + 1) * frames.len() / COLUMNS).max(from + 1).min(frames.len());
        let known = frames
            .get(from..to)
            .unwrap_or_default()
            .iter()
            .filter(|frame| **frame != UNKNOWN);
        let (mut sum, mut count) = ([0.0f32; 3], 0.0f32);
        for frame in known {
            for (slot, value) in sum.iter_mut().zip(frame) {
                *slot += f32::from(*value);
            }
            count += 1.0;
        }
        if count > 0.0 {
            lift(sum.map(|v| v / count), 1.12, 0.0)
        } else {
            rest.map_or([96, 96, 100], |rest| rest[column].map(|v| (f32::from(v) * 0.7) as u8))
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_title_always_has_the_same_ribbon_and_another_has_another() {
        let picture: Vec<[u8; 4]> = (0..64 * 64)
            .map(|i| [(i % 64 * 4) as u8, 90, (i / 64 * 4) as u8, 255])
            .collect();
        let matter = matter(&picture, 64);
        assert_eq!(from_picture(&matter, 5), from_picture(&matter, 5));
        assert_ne!(from_picture(&matter, 5), from_picture(&matter, 6));
        // Le bleu de l'image croît vers le bas : la fin du ruban est plus bleue que son début.
        let blue = |part: &[[u8; 3]]| part.iter().map(|c| u32::from(c[2])).sum::<u32>() / part.len() as u32;
        let strip = from_picture(&matter, 5);
        assert!(blue(&strip[150..]) > blue(&strip[..50]));
    }

    #[test]
    fn a_reel_gives_its_colors_in_order_and_the_rest_fills_the_gaps() {
        let mut frames = vec![[200, 20, 20]; 300];
        frames.extend(vec![UNKNOWN; 300]);
        let strip = from_reel(&frames, Some(&[[100, 100, 200]; COLUMNS]));
        assert!(strip[10][0] > 180 && strip[10][2] < 40, "{:?}", strip[10]);
        assert_eq!(strip[150], [70, 70, 140]);
        // Un court métrage : moins de vignettes que de colonnes, de larges bandes.
        let short = from_reel(&[[20, 200, 20], [20, 20, 200]], None);
        assert!(short[0][1] > short[0][2] && short[COLUMNS - 1][2] > short[COLUMNS - 1][1]);
        assert_eq!(from_reel(&[], None)[0], [96, 96, 100]);
    }

    #[test]
    fn a_dark_frame_is_known_and_lifted() {
        assert_ne!(mean([[0, 0, 0]; 9].into_iter()), UNKNOWN);
        let strip = from_reel(&[[12, 8, 4]; 4], None);
        assert!(strip[0][0] >= 80, "{:?}", strip[0]);
        // Presque noire : du gris, jamais le bruit de la compression.
        let [r, g, b] = from_reel(&[[2, 2, 3]; 4], None)[0];
        assert!(b.abs_diff(r) < 3 && b.abs_diff(g) < 3, "{r} {g} {b}");
    }
}
