//! L'ARC-EN-CIEL : la place de chaque affiche d'après son ton. Les colorées d'abord, le long des teintes ; puis les
//! grises, de la plus claire à la plus sombre ; enfin celles qu'on n'a pas encore lues.
use std::cmp::Ordering;

use crate::appearance::picture::Tone;

/// Où commence l'arc-en-ciel : juste avant le rouge, entre les roses et lui.
const FIRST_HUE: f32 = 14.0;

/// La place d'une affiche. PUR.
pub fn compare(a: Option<&Tone>, b: Option<&Tone>, reversed: bool) -> Ordering {
    let class = |tone: Option<&Tone>| match tone {
        Some(Tone { hue: Some(_), .. }) => 0u8,
        Some(_) => 1,
        None => 2,
    };
    class(a).cmp(&class(b)).then_with(|| {
        let (Some(a), Some(b)) = (a, b) else {
            return Ordering::Equal;
        };
        let turn = |hue: f32| (hue - FIRST_HUE).rem_euclid(360.0);
        match (a.hue, b.hue) {
            (Some(x), Some(y)) if reversed => turn(y).total_cmp(&turn(x)),
            (Some(x), Some(y)) => turn(x).total_cmp(&turn(y)),
            _ => b.light.total_cmp(&a.light),
        }
    })
}

/// Les rangs des affiches, dans l'ordre de l'arc-en-ciel ; à ton égal, l'ordre reçu. PUR.
pub fn ranks(tones: &[Option<Tone>], reversed: bool) -> Vec<usize> {
    let mut ranks: Vec<usize> = (0..tones.len()).collect();
    ranks.sort_by(|a, b| compare(tones[*a].as_ref(), tones[*b].as_ref(), reversed));
    ranks
}

const SIDES: [&str; 4] = ["maxHeight", "fillHeight", "maxWidth", "fillWidth"];

/// L'adresse d'une petite image de la même affiche : elle suffit à sa couleur. PUR.
pub fn small(url: &str) -> String {
    let Some((path, query)) = url.split_once('?') else {
        return url.to_owned();
    };
    let parts: Vec<String> = query
        .split('&')
        .map(|part| match part.split_once('=') {
            Some((name, _)) if SIDES.iter().any(|side| name.eq_ignore_ascii_case(side)) => format!("{name}=96"),
            _ => part.to_owned(),
        })
        .collect();
    format!("{path}?{}", parts.join("&"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::appearance::picture::TINTS;

    fn tone(hue: Option<f32>, light: f32) -> Tone {
        Tone {
            hue,
            light,
            tints: [[0; 3]; TINTS],
        }
    }

    #[test]
    fn a_rainbow_then_the_greys_then_what_is_not_read_yet() {
        let red = tone(Some(28.0), 0.5);
        let blue = tone(Some(250.0), 0.5);
        let rose = tone(Some(5.0), 0.5);
        let (white, black) = (tone(None, 0.9), tone(None, 0.1));
        let mut all = [None, Some(&black), Some(&rose), Some(&blue), Some(&white), Some(&red)];
        all.sort_by(|a, b| compare(*a, *b, false));
        assert_eq!(
            all,
            [Some(&red), Some(&blue), Some(&rose), Some(&white), Some(&black), None]
        );
        // À l'envers, les grises restent à la fin.
        all.sort_by(|a, b| compare(*a, *b, true));
        assert_eq!(
            all,
            [Some(&rose), Some(&blue), Some(&red), Some(&white), Some(&black), None]
        );
        assert_eq!(ranks(&[None, Some(blue), Some(red), Some(blue)], false), [2, 1, 3, 0]);
    }

    #[test]
    fn a_color_is_read_from_a_small_picture() {
        assert_eq!(
            small("https://h/Items/4/Images/Primary?maxHeight=450&quality=85&tag=ab"),
            "https://h/Items/4/Images/Primary?maxHeight=96&quality=85&tag=ab"
        );
        assert_eq!(small("https://h/x.jpg"), "https://h/x.jpg");
    }
}
