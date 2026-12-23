//! LA PEAU D'UN FILM, tirée des pixels de son image. PUR, testé.
//!
//! Le FOND est la teinte qui tient le plus de place parmi les tons sombres et moyens (c'est
//! l'ambiance ; un ciel blanc ou un papier d'affiche ne compte guère). Un jaune fait un beau trait
//! et un fond olive : quand il domine une image qui a aussi une teinte froide ou rouge, c'est
//! elle qui fait le fond, et lui la couleur vive.
//!
//! La couleur VIVE est celle qui TRANCHE. Sur un fond froid ou vert, elle est loin de lui : la plus vive des
//! petites zones (une lanterne, un champignon), de préférence chaude. Aucune ne s'y voit ? C'est souvent
//! que la lumière la mange : sous un éclairage turquoise, un manteau rouge n'a presque plus de rouge dans
//! ses pixels, et l'œil le voit rouge. On cherche alors ce qui s'écarte le plus du reste de l'image, à
//! clarté égale. Sur un fond chaud, sa propre teinte, portée au vif, tranche déjà par sa clarté.
use crate::theme::Skin;
use crate::theme::oklch::{Lch, decode_table, lch_of_bytes, turn};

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
const SPARK: f32 = 0.0015;
/// Les fonds chauds : leur propre teinte fait une belle couleur vive.
const WARM_GROUND: std::ops::Range<f32> = 15.0..105.0;
/// Les bruns qui cèdent le fond à une verdure (ou un ciel) presque aussi présente, et la part qu'il lui faut.
const BROWN: std::ops::Range<f32> = 15.0..58.0;
const GREENERY: std::ops::Range<f32> = 105.0..335.0;
const RIVAL_OF_BROWN: f32 = 0.6;
/// Une couleur vive est à cette distance au moins d'un fond froid (degrés).
const APART: f32 = 58.0;
/// Rien ne tranche dans l'image : un corail, qui va à tous les fonds froids.
const CORAL: f32 = 35.0;
/// L'intensité d'une couleur vive qu'on a devinée, pas lue.
const GUESSED: f32 = 0.15;
/// La demi-largeur d'une famille de teintes.
const FAMILY: f32 = 22.0;
/// Sous cette intensité, un pixel n'a pas de couleur.
const GREY: f32 = 0.022;

/// La clarté où chaque teinte est la plus belle : un jaune est clair, un rouge ne l'est pas.
const NATURAL: [(f32, f32); 9] = [
    (0.0, 0.73),
    (25.0, 0.71),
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

/// Une famille de teintes : sa teinte moyenne, la mesure (`what`) de son meilleur cinquième — une
/// foule de tons éteints ne ternit pas une couleur franche — et sa part des pixels.
fn family(pixels: &[Lch], at: f32, weight: impl Fn(&Lch) -> f32, what: impl Fn(&Lch) -> f32) -> (f32, f32, f32) {
    let (mut x, mut y, mut best) = (0.0, 0.0, Vec::new());
    for pixel in pixels.iter().filter(|p| gap(p.hue, at) < FAMILY) {
        let w = weight(pixel);
        let (sin, cos) = pixel.hue.to_radians().sin_cos();
        x += cos * w;
        y += sin * w;
        best.push(what(pixel));
    }
    if best.is_empty() {
        return (at, 0.0, 0.0);
    }
    best.sort_by(f32::total_cmp);
    let top = &best[best.len() * 4 / 5..];
    (
        f32::atan2(y, x).to_degrees().rem_euclid(360.0),
        top.iter().sum::<f32>() / top.len() as f32,
        best.len() as f32 / pixels.len() as f32,
    )
}

/// Le poids d'un pixel dans l'ambiance.
fn ambient_weight(p: &Lch) -> f32 {
    p.chroma * (1.15 - p.light).clamp(0.25, 1.0)
}

/// Ce qu'un pixel a de vif : son intensité, si l'on y voit assez clair.
fn vividness(p: &Lch) -> f32 {
    p.chroma * ((p.light - 0.22) / 0.33).clamp(0.0, 1.0)
}

/// Le poids d'un pixel dans ce qui saute aux yeux.
fn vivid_weight(p: &Lch) -> f32 {
    p.chroma * vividness(p)
}

/// Le fond : la famille de teintes qui fait l'ambiance.
fn ground_of(coloured: &[Lch]) -> Option<f32> {
    let mut wheel: Wheel = [0.0; BINS];
    for pixel in coloured {
        wheel[bin_of(pixel.hue)] += ambient_weight(pixel);
    }
    let wheel = smooth(&wheel);
    let mut first = peak(&wheel, |_| true)?;
    // Cède la place à une teinte lointaine de `to` qui pèse au moins `share` de la première.
    let yields = |first: usize, to: &std::ops::Range<f32>, share: f32| {
        let hue = center(first);
        peak(&wheel, |other| gap(other, hue) >= FAR && to.contains(&other))
            .filter(|rival| wheel[*rival] >= wheel[first] * share)
    };
    if BROWN.contains(&center(first))
        && let Some(rival) = yields(first, &GREENERY, RIVAL_OF_BROWN)
    {
        first = rival;
    }
    if DULL_GROUND.contains(&center(first))
        && let Some(rival) = yields(first, &COOL, RIVAL)
    {
        first = rival;
    }
    Some(center(first))
}

/// Les familles de teintes vives, de la plus forte à la plus faible : `(teinte, intensité, part)`.
fn vivid_families(coloured: &[Lch]) -> Vec<(f32, f32, f32)> {
    let mut wheel: Wheel = [0.0; BINS];
    for pixel in coloured {
        wheel[bin_of(pixel.hue)] += vivid_weight(pixel);
    }
    let wheel = smooth(&wheel);
    let (mut taken, mut found): (Vec<f32>, Vec<(f32, f32, f32)>) = (Vec::new(), Vec::new());
    while let Some(bin) = peak(&wheel, |hue| taken.iter().all(|other| gap(hue, *other) >= FAMILY * 1.5)) {
        let hue = center(bin);
        taken.push(hue);
        found.push(family(coloured, hue, vivid_weight, vividness));
    }
    found
}

/// La couleur vive : sa teinte et son intensité.
fn key_of(pixels: &[Lch], coloured: &[Lch], ground: f32) -> (f32, f32) {
    let families = vivid_families(coloured);
    let warm = WARM_GROUND.contains(&ground);
    let score = |(hue, chroma, share): &(f32, f32, f32)| {
        let away = gap(*hue, ground);
        let fit = match warm {
            true if away < 28.0 => 1.35,
            true if away < 60.0 => 0.7,
            true => 1.0,
            false if away < APART => return 0.0,
            false => {
                let hot = *hue < 112.0 || *hue >= 330.0;
                (if hot { 1.25 } else { 1.0 }) * (1.0 + 0.7 * (away - 60.0) / 120.0)
            }
        };
        chroma * (share / 0.1).min(1.0).powf(0.15) * fit
    };
    let best = families
        .iter()
        .filter(|(_, chroma, share)| *share >= SPARK && *chroma >= 0.05)
        .map(|family| (score(family), family))
        .filter(|(score, _)| *score > 0.0)
        .max_by(|a, b| a.0.total_cmp(&b.0));
    if let Some((_, (hue, chroma, _))) = best {
        return (*hue, *chroma);
    }
    if warm {
        let own = families.iter().max_by(|a, b| a.1.total_cmp(&b.1));
        return own.map_or((ground, 0.0), |(hue, chroma, _)| (*hue, *chroma));
    }
    match standing_out(pixels) {
        Some(hue) if gap(hue, ground) >= 60.0 && (hue < 112.0 || hue >= 330.0) => (hue, GUESSED),
        _ => (CORAL, GUESSED),
    }
}

/// La teinte de ce qui s'écarte le plus du reste de l'image, à clarté égale : la couleur que l'œil rend à un
/// objet sous une lumière colorée. `None` : tout y a la même.
fn standing_out(pixels: &[Lch]) -> Option<f32> {
    const BANDS: usize = 11;
    let flat = |p: &Lch| {
        let (sin, cos) = p.hue.to_radians().sin_cos();
        (p.chroma * cos, p.chroma * sin)
    };
    let band = |p: &Lch| ((p.light * 10.0) as usize).min(BANDS - 1);
    let mut means = [(0.0f32, 0.0f32, 0.0f32); BANDS];
    for pixel in pixels {
        let ((a, b), mean) = (flat(pixel), &mut means[band(pixel)]);
        *mean = (mean.0 + a, mean.1 + b, mean.2 + 1.0);
    }
    let mut apart: Vec<(f32, f32, f32)> = pixels
        .iter()
        .filter(|p| p.light >= 0.25)
        .map(|p| {
            let ((a, b), mean) = (flat(p), means[band(p)]);
            let (x, y) = (a - mean.0 / mean.2, b - mean.1 / mean.2);
            (x.hypot(y), x, y)
        })
        .collect();
    apart.sort_by(|a, b| b.0.total_cmp(&a.0));
    apart.truncate((apart.len() / 50).max(1));
    let (force, x, y) = apart.iter().fold((0.0, 0.0, 0.0), |sum, one| {
        (sum.0 + one.0, sum.1 + one.1, sum.2 + one.2)
    });
    (force / apart.len().max(1) as f32 > 0.02).then(|| f32::atan2(y, x).to_degrees().rem_euclid(360.0))
}

fn bin_of(hue: f32) -> usize {
    ((hue / STEP) as usize).min(BINS - 1)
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
    let coloured: Vec<Lch> = pixels.iter().copied().filter(|p| p.chroma >= GREY).collect();
    let Some(ground) = ground_of(&coloured) else {
        // En noir et blanc : un fond presque neutre, et du blanc pour couleur vive.
        return Some(Skin::GRAPHITE);
    };
    let (hue, ground_chroma, _) = family(&coloured, ground, ambient_weight, |p| p.chroma);
    let (key_hue, key_chroma) = key_of(&pixels, &coloured, hue);
    let skin = Skin {
        hue,
        // Une image presque grise garde un fond presque gris, même si son titre est rouge.
        chroma: (ground_chroma * 0.55).min(mean * 1.3).clamp(0.012, 0.085),
        key_hue,
        key_chroma: (key_chroma * 1.1).clamp(0.12, 0.19),
        key_light: natural_light(key_hue),
    };
    Some(skin.clamped())
}

#[cfg(test)]
#[path = "pick_tests.rs"]
mod tests;
