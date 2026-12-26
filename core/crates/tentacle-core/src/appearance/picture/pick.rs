//! LA PEAU D'UN FILM, tirée des pixels de son image. PUR, testé.
//!
//! La règle : ce que l'œil RETIENT de l'image. Un titre bleu donne du bleu, une image presque sans couleur un
//! accent sobre — jamais une couleur qu'elle n'a pas.
//!
//! - L'ÉCLAT d'un pixel (`punch`) dit s'il se voit comme une couleur. La peau, le bois, la terre et la lumière
//!   d'une lampe ont tous un peu d'orange, et l'œil n'y voit pas une couleur : une teinte chaude ne compte
//!   qu'au-delà de ce qu'ils ont (`plain`). Un désert de Blade Runner passe, un visage non.
//! - Le FOND est la teinte qui tient le plus de place parmi les tons sombres et moyens (l'ambiance). Un jaune fait
//!   un beau trait et un fond olive : une teinte froide assez présente prend alors sa place.
//! - La couleur VIVE est la famille de teintes la plus forte, éclat et surface ensemble, celle du fond comprise.
//!   Une teinte qui tranche sur le fond a un avantage, petit : un feu dans la nuit bleue l'emporte, trois lampes non.
//! - L'intensité rendue suit celle de l'image : du franc au franc, du pâle au pâle.
use super::super::oklch::{Lch, decode_table, lch_of_bytes, turn};
use super::super::skin::Skin;

const BINS: usize = 72;
const STEP: f32 = 360.0 / BINS as f32;
/// Une teinte est « éloignée » du fond à partir de là (degrés).
const FAR: f32 = 48.0;
/// Les teintes qui font un fond terne (l'olive) et un beau trait.
const DULL_GROUND: std::ops::Range<f32> = 58.0..128.0;
/// Celles, froides, qui prennent alors sa place, et la part du fond qu'elles doivent peser.
const COOL: std::ops::Range<f32> = 135.0..335.0;
const RIVAL: f32 = 0.2;
/// Une petite zone très vive compte ; en dessous de cette part, c'est du bruit pour la couleur vive.
const SPARK: f32 = 0.004;
/// Au-delà de cette part de l'image, une couleur plus étendue ne compte pas plus.
const AMPLE: f32 = 0.3;
/// L'avantage d'une teinte éloignée du fond, et celui, plus grand, d'une teinte éloignée ET plus franche que lui :
/// un feu dans la nuit, un lama roux sur la neige. Un violet franc ne cède pas à un rouge qui l'est moins.
const APART: f32 = 0.2;
const FIRE: f32 = 0.4;
/// La demi-largeur d'une famille de teintes.
const FAMILY: f32 = 22.0;
/// Sous cette intensité, un pixel n'a pas de couleur.
const GREY: f32 = 0.022;
/// L'éclat d'une image pâle, et celui d'une image franche : entre les deux, l'accent passe du sobre au vif.
const PALE: f32 = 0.024;
const FRANK: f32 = 0.066;
/// La teinte d'un accent sobre quand l'image n'en a pas : l'argent froid.
const SILVER: f32 = 245.0;

/// La clarté où chaque teinte est la plus belle : un jaune est clair, un rouge ne l'est pas.
const NATURAL: [(f32, f32); 9] = [
    (0.0, 0.73),
    (20.0, 0.69),
    (55.0, 0.78),
    (95.0, 0.87),
    (140.0, 0.84),
    (190.0, 0.83),
    (250.0, 0.77),
    (300.0, 0.75),
    (360.0, 0.73),
];

fn natural_light(hue: f32) -> f32 {
    let next = NATURAL
        .iter()
        .position(|(at, _)| *at > hue)
        .unwrap_or(NATURAL.len() - 1)
        .max(1);
    let ((from, low), (to, high)) = (NATURAL[next - 1], NATURAL[next]);
    low + (high - low) * (hue - from) / (to - from)
}

/// Un rouge écrit en clair se lit corail : il s'écarte un peu de l'orange, qui reste à sa place.
fn true_red(hue: f32) -> f32 {
    const RED: f32 = 18.0;
    const ORANGE: f32 = 42.0;
    if !(RED..ORANGE).contains(&hue) {
        return hue;
    }
    RED + (hue - RED).powi(2) / (ORANGE - RED)
}

fn gap(a: f32, b: f32) -> f32 {
    turn(a, b).abs()
}

type Wheel = [f32; BINS];

fn center(bin: usize) -> f32 {
    (bin as f32 + 0.5) * STEP
}

/// Un cercle des teintes lissé sur ±15° : une teinte étalée vaut un pic étroit.
fn smooth(wheel: &Wheel) -> Wheel {
    const KERNEL: [f32; 4] = [1.0, 0.8, 0.45, 0.15];
    std::array::from_fn(|i| {
        let side = |k: usize| (wheel[(i + k) % BINS] + wheel[(i + BINS - k) % BINS]) * KERNEL[k];
        wheel[i] + side(1) + side(2) + side(3)
    })
}

/// La case la plus haute parmi celles que `keep` retient.
fn peak(wheel: &Wheel, keep: impl Fn(f32) -> bool) -> Option<usize> {
    (0..BINS)
        .filter(|bin| wheel[*bin] > 0.0 && keep(center(*bin)))
        .max_by(|a, b| wheel[*a].total_cmp(&wheel[*b]))
}

/// Ce qu'une teinte a d'intensité dans un visage, une planche, la terre ou sous une lampe : en deçà, on n'y voit
/// pas une couleur. Le plus fort à l'orange, nul hors des teintes chaudes.
fn plain(hue: f32) -> f32 {
    const ORANGE: f32 = 58.0;
    const REACH: f32 = 46.0;
    const SKIN: f32 = 0.085;
    SKIN * (1.0 - (gap(hue, ORANGE) / REACH).powi(2)).max(0.0)
}

/// L'éclat d'un pixel : ce que l'œil y voit de couleur. Un ton sombre en montre plus qu'un ton clair à
/// intensité égale (une nuit bleue est bleue) ; dans le noir, plus rien ne se voit.
fn punch(p: &Lch) -> f32 {
    let seen = ((p.light - 0.14) / 0.2).clamp(0.0, 1.0);
    (p.chroma - plain(p.hue)).max(0.0) * (0.6 / p.light.max(0.3)).sqrt() * seen
}

/// Le poids d'un pixel dans l'ambiance : son éclat, un ciel blanc ou un papier d'affiche ne comptant guère.
fn ambient_weight(p: &Lch) -> f32 {
    punch(p) * (1.15 - p.light).clamp(0.25, 1.0)
}

/// Une famille de teintes.
#[derive(Clone, Copy, Debug)]
struct Family {
    hue: f32,
    /// L'éclat et l'intensité de son meilleur cinquième : une foule de tons éteints ne ternit pas une couleur
    /// franche.
    punch: f32,
    chroma: f32,
    /// Sa part de l'image.
    share: f32,
}

impl Family {
    fn around(pixels: &[Lch], at: f32) -> Self {
        let (mut x, mut y, mut own) = (0.0, 0.0, Vec::new());
        for pixel in pixels.iter().filter(|p| gap(p.hue, at) < FAMILY) {
            let punch = punch(pixel);
            let (sin, cos) = pixel.hue.to_radians().sin_cos();
            x += cos * punch;
            y += sin * punch;
            if punch > GREY {
                own.push((punch, pixel.chroma));
            }
        }
        own.sort_by(|a, b| b.0.total_cmp(&a.0));
        let share = own.len() as f32 / pixels.len() as f32;
        own.truncate(own.len().div_ceil(5));
        let top = |of: fn(&(f32, f32)) -> f32| own.iter().map(of).sum::<f32>() / own.len().max(1) as f32;
        Self {
            hue: if own.is_empty() {
                at
            } else {
                f32::atan2(y, x).to_degrees().rem_euclid(360.0)
            },
            punch: top(|one| one.0),
            chroma: top(|one| one.1),
            share,
        }
    }

    /// Ce qu'elle a de force dans l'image : son éclat, puis la place qu'elle tient.
    fn force(&self) -> f32 {
        self.punch * (self.share / AMPLE).min(1.0).powf(0.35)
    }
}

/// Le fond : la famille de teintes qui fait l'ambiance.
fn ground_of(wheel: &Wheel) -> Option<f32> {
    let first = peak(wheel, |_| true)?;
    let hue = center(first);
    if !DULL_GROUND.contains(&hue) {
        return Some(hue);
    }
    peak(wheel, |other| gap(other, hue) >= FAR && COOL.contains(&other))
        .filter(|rival| wheel[*rival] >= wheel[first] * RIVAL)
        .map(center)
        .or(Some(hue))
}

fn wheel_of(pixels: &[Lch], weight: impl Fn(&Lch) -> f32) -> Wheel {
    let mut wheel: Wheel = [0.0; BINS];
    for pixel in pixels {
        wheel[((pixel.hue / STEP) as usize).min(BINS - 1)] += weight(pixel);
    }
    smooth(&wheel)
}

/// Les familles de teintes de l'image, chacune à sa distance des autres.
fn families(pixels: &[Lch]) -> Vec<Family> {
    let wheel = wheel_of(pixels, |p| punch(p).powi(2));
    let (mut taken, mut found): (Vec<f32>, Vec<Family>) = (Vec::new(), Vec::new());
    while let Some(bin) = peak(&wheel, |hue| taken.iter().all(|other| gap(hue, *other) >= FAMILY * 1.5)) {
        taken.push(center(bin));
        found.push(Family::around(pixels, center(bin)));
    }
    found.retain(|family| family.share >= SPARK);
    found
}

/// La famille qui fait la couleur vive.
fn key_of(families: &[Family], ground: &Family) -> Option<Family> {
    let score = |family: &Family| {
        let apart = ((gap(family.hue, ground.hue) - 45.0) / 45.0).clamp(0.0, 1.0);
        let franker = ((family.punch / ground.punch.max(GREY) - 1.0) / 0.35).clamp(0.0, 1.0);
        family.force() * (1.0 + apart * (APART + FIRE * franker))
    };
    families.iter().copied().max_by(|a, b| score(a).total_cmp(&score(b)))
}

/// L'accent d'une image presque sans couleur : clair, à peine teinté de ce qu'elle a. Un sépia donne un
/// champagne, une brume un gris de glace, un noir et blanc de l'argent.
fn sober(pixels: &[Lch], mean: f32) -> (f32, f32, f32) {
    let (x, y) = pixels.iter().filter(|p| p.light > 0.15).fold((0.0, 0.0), |(x, y), p| {
        let (sin, cos) = p.hue.to_radians().sin_cos();
        (x + cos * p.chroma, y + sin * p.chroma)
    });
    let count = pixels.len().max(1) as f32;
    // Des teintes de tous bords s'annulent : il n'en reste rien à montrer.
    let cast = x.hypot(y) / count;
    let own = f32::atan2(y, x).to_degrees().rem_euclid(360.0);
    let hue = if cast < 0.008 {
        SILVER
    } else if (20.0..110.0).contains(&own) {
        own.max(78.0)
    } else {
        own
    };
    (hue, (mean * 1.1).clamp(0.022, 0.075), 0.87)
}

/// La peau d'une image, d'après ses pixels réduits (RGBA). Une image sans un pixel opaque n'en a pas.
pub fn skin_of(rgba: &[[u8; 4]]) -> Option<Skin> {
    let table = decode_table();
    let pixels: Vec<Lch> = rgba
        .iter()
        .filter(|pixel| pixel[3] > 200)
        .map(|[r, g, b, _]| lch_of_bytes(*r, *g, *b, &table))
        .collect();
    if pixels.is_empty() {
        return None;
    }
    let mean = pixels.iter().map(|p| p.chroma).sum::<f32>() / pixels.len() as f32;
    if mean < 0.004 {
        // En noir et blanc : un fond presque neutre, et du blanc pour couleur vive.
        return Some(Skin::GRAPHITE);
    }
    let (pale_hue, pale_chroma, pale_light) = sober(&pixels, mean);
    let ground = ground_of(&wheel_of(&pixels, ambient_weight)).unwrap_or(pale_hue);
    let ambient = Family::around(&pixels, ground);
    let vivid = |force: f32| ((force - PALE) / (FRANK - PALE)).clamp(0.0, 1.0);
    let key = key_of(&families(&pixels), &ambient);
    let frank = key.map_or(0.0, |key| vivid(key.force()));
    let line = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let (key_hue, own_chroma) = key.map_or((pale_hue, 0.0), |key| (true_red(key.hue), key.chroma));
    let skin = Skin {
        hue: ambient.hue,
        // Une image presque grise garde un fond presque gris, même si son titre est rouge.
        chroma: (ambient.chroma * 0.55).min(mean * 1.3).clamp(0.012, 0.085),
        key_hue: if frank > 0.0 { key_hue } else { pale_hue },
        key_chroma: line(pale_chroma, (own_chroma * 1.1).clamp(0.1, 0.19), frank),
        key_light: line(pale_light, natural_light(key_hue), frank),
    };
    Some(skin.clamped())
}

#[cfg(test)]
#[path = "pick_tests.rs"]
mod tests;
