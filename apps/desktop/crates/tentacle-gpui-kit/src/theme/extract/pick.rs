//! LA PEAU D'UN FILM, tirée des pixels de son image. PUR, testé.
//!
//! Le FOND est la teinte qui tient le plus de place parmi les tons sombres et moyens (c'est
//! l'ambiance ; un ciel blanc ou un papier d'affiche ne compte guère). Un jaune fait un beau trait
//! et un fond olive : quand il domine une image qui a aussi une teinte froide ou rouge, c'est
//! elle qui fait le fond, et lui la couleur vive.
//!
//! La couleur VIVE est celle qui saute aux yeux : les teintes de l'image concourent, chacune par
//! l'intensité de ses pixels les plus vifs, un peu par sa place, un peu par son écart au fond.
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
/// En dessous de cette part de l'image, une couleur est du bruit.
const NOISE: f32 = 0.004;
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
    let first = peak(&wheel, |_| true)?;
    let hue = center(first);
    if DULL_GROUND.contains(&hue)
        && let Some(rival) = peak(&wheel, |other| gap(other, hue) >= FAR && COOL.contains(&other))
        && wheel[rival] >= wheel[first] * RIVAL
    {
        return Some(center(rival));
    }
    Some(hue)
}

/// La couleur vive : le concours des familles. Rend sa teinte et son intensité.
fn key_of(coloured: &[Lch], ground: f32) -> (f32, f32) {
    let mut wheel: Wheel = [0.0; BINS];
    for pixel in coloured {
        wheel[bin_of(pixel.hue)] += vivid_weight(pixel);
    }
    let wheel = smooth(&wheel);
    let mut taken: Vec<f32> = Vec::new();
    let mut best = (0.0, (ground, 0.0));
    // Les pics, du plus fort au plus faible, chacun dans sa famille.
    while let Some(bin) = peak(&wheel, |hue| taken.iter().all(|other| gap(hue, *other) >= FAMILY * 1.5)) {
        let hue = center(bin);
        taken.push(hue);
        let (mean, chroma, share) = family(coloured, hue, vivid_weight, vividness);
        if share < NOISE {
            continue;
        }
        let place = (share / 0.1).min(1.0).powf(0.15);
        let away = 1.0 + 1.5 * ((gap(mean, ground) - 40.0) / 80.0).clamp(0.0, 1.0);
        let score = chroma * place * away;
        if score > best.0 {
            best = (score, (mean, chroma));
        }
    }
    best.1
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
    let (key_hue, key_chroma) = key_of(&coloured, hue);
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
mod tests {
    use super::*;

    fn scene(parts: &[([u8; 3], usize)]) -> Vec<[u8; 4]> {
        let whole = |([r, g, b], count): &([u8; 3], usize)| vec![[*r, *g, *b, 255]; *count];
        parts.iter().flat_map(whole).collect()
    }

    #[test]
    fn a_blue_scene_with_a_red_coat_gives_both() {
        let skin = skin_of(&scene(&[([20, 70, 90], 900), ([200, 60, 50], 100)])).expect("une peau");
        assert!(gap(skin.hue, 220.0) < 20.0, "fond {}", skin.hue);
        assert!(gap(skin.key_hue, 27.0) < 15.0, "vive {}", skin.key_hue);
    }

    #[test]
    fn a_yellow_poster_with_a_blue_corner_takes_blue_for_its_ground() {
        let skin = skin_of(&scene(&[([240, 215, 40], 600), ([20, 70, 140], 300)])).expect("une peau");
        assert!(gap(skin.hue, 255.0) < 25.0, "fond {}", skin.hue);
        assert!(gap(skin.key_hue, 100.0) < 20.0, "vive {}", skin.key_hue);
    }

    #[test]
    fn a_few_stray_pixels_are_not_a_color() {
        let skin = skin_of(&scene(&[([30, 90, 70], 2000), ([190, 70, 120], 2)])).expect("une peau");
        assert!(gap(skin.key_hue, skin.hue) < 30.0, "{skin:?}");
    }

    #[test]
    fn a_grey_picture_stays_neutral_and_an_empty_one_has_none() {
        assert_eq!(skin_of(&scene(&[([90, 90, 90], 64)])), Some(Skin::GRAPHITE));
        assert!(skin_of(&[]).is_none() && skin_of(&[[200, 0, 0, 0]; 8]).is_none());
    }
}
