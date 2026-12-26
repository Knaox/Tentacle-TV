//! OKLCH, l'espace où la peau se pense : une clarté, une intensité, une teinte que l'œil juge
//! égales d'un bout à l'autre du cercle (CSS Color 4). PUR.
use super::color::Srgb;

/// Une couleur en clarté (0 → 1), intensité (0 → 0,4) et teinte (degrés).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Lch {
    pub light: f32,
    pub chroma: f32,
    pub hue: f32,
}

/// Ce que tient tout texte : l'AA de WCAG (4,5:1), avec un souffle pour l'arrondi des octets.
pub const READABLE: f32 = 4.6;

/// L'écart signé le plus court d'une teinte à l'autre (−180 → 180).
pub fn turn(from: f32, to: f32) -> f32 {
    (to - from + 540.0).rem_euclid(360.0) - 180.0
}

/// OKLCH → sRGB. Hors du gamut, l'intensité baisse jusqu'à y rentrer (la teinte et la clarté tiennent).
pub fn oklch(light: f32, chroma: f32, hue: f32, a: f32) -> Srgb {
    let (sin, cos) = hue.to_radians().sin_cos();
    let at = |c: f32| to_linear(light, c * cos, c * sin);
    let fits = |rgb: &[f32; 3]| rgb.iter().all(|v| (-0.0005..=1.0005).contains(v));
    let mut rgb = at(chroma);
    if !fits(&rgb) {
        let (mut low, mut high) = (0.0, chroma);
        for _ in 0..12 {
            let middle = (low + high) / 2.0;
            if fits(&at(middle)) {
                low = middle;
            } else {
                high = middle;
            }
        }
        rgb = at(low);
    }
    let [r, g, b] = rgb.map(encode);
    Srgb { r, g, b, a }
}

/// sRGB → OKLCH.
pub fn lch(color: Srgb) -> Lch {
    from_linear([color.r, color.g, color.b].map(decode))
}

/// Un pixel (octets sRGB) en OKLCH : la voie rapide de l'extraction (`decode` par table).
pub fn lch_of_bytes(r: u8, g: u8, b: u8, table: &[f32; 256]) -> Lch {
    from_linear([r, g, b].map(|v| table[usize::from(v)]))
}

/// La table sRGB → linéaire des 256 octets (`lch_of_bytes`).
pub fn decode_table() -> [f32; 256] {
    std::array::from_fn(|v| decode(v as f32 / 255.0))
}

/// La luminance relative (WCAG) d'une couleur opaque.
pub fn luminance(color: Srgb) -> f32 {
    0.2126 * decode(color.r) + 0.7152 * decode(color.g) + 0.0722 * decode(color.b)
}

/// Le contraste WCAG de deux couleurs opaques.
pub fn contrast(a: Srgb, b: Srgb) -> f32 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// `top` (avec son opacité) posé sur `below` (opaque).
pub fn over(top: Srgb, below: Srgb) -> Srgb {
    let mix = |t: f32, b: f32| t * top.a + b * (1.0 - top.a);
    Srgb {
        r: mix(top.r, below.r),
        g: mix(top.g, below.g),
        b: mix(top.b, below.b),
        a: 1.0,
    }
}

fn to_linear(light: f32, a: f32, b: f32) -> [f32; 3] {
    let l = (light + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
    let m = (light - 0.105_561_346 * a - 0.063_854_17 * b).powi(3);
    let s = (light - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
    [
        4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s,
        -1.268_438 * l + 2.609_757_4 * m - 0.341_319_4 * s,
        -0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s,
    ]
}

fn from_linear([r, g, b]: [f32; 3]) -> Lch {
    let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    let x = 1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s;
    let y = 0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s;
    Lch {
        light: 0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        chroma: x.hypot(y),
        hue: y.atan2(x).to_degrees().rem_euclid(360.0),
    }
}

fn encode(value: f32) -> f32 {
    let v = value.clamp(0.0, 1.0);
    if v <= 0.003_130_8 {
        v * 12.92
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    }
}

fn decode(value: f32) -> f32 {
    if value <= 0.040_45 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_color_goes_and_comes_back() {
        for [r, g, b] in [[0.486, 0.227, 0.929], [0.1, 0.5, 0.3], [0.9, 0.9, 0.2]] {
            let from = Srgb { r, g, b, a: 1.0 };
            let Lch { light, chroma, hue } = lch(from);
            let back = oklch(light, chroma, hue, 1.0);
            for (was, is) in [(r, back.r), (g, back.g), (b, back.b)] {
                assert!((was - is).abs() < 0.002, "{from:?} → {back:?}");
            }
        }
    }

    #[test]
    fn a_color_out_of_gamut_keeps_its_hue_and_light() {
        let back = lch(oklch(0.86, 0.3, 250.0, 1.0));
        assert!(
            turn(back.hue, 250.0).abs() < 2.0 && (back.light - 0.86).abs() < 0.01,
            "{back:?}"
        );
    }

    #[test]
    fn a_turn_takes_the_short_way() {
        assert_eq!(turn(350.0, 10.0), 20.0);
        assert_eq!(turn(10.0, 350.0), -20.0);
    }
}
