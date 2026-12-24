//! LE TRAIT de la barre de lecture : où finit chaque part, quelle épaisseur, quelle encre — PUR —, puis sa peinture,
//! d'un seul geste. Fin au repos, il s'épaissit sous le pointeur ; le chapitre visé, un peu plus que les autres.
//!
//! Quatre tons de blanc, du plus discret au plus franc : ce qui reste, ce qui est chargé, ce que le pointeur
//! vise, ce qui est lu. Une ombre douce le détache d'une image claire. Aucune couleur : ni celle du film, ni une autre.

use gpui::{App, Bounds, BoxShadow, Corners, Pixels, Window, fill, point, px, size};
use tentacle_gpui_kit::theme::hex_alpha;

/// L'épaisseur au repos, sous le pointeur, puis celle du chapitre visé (points).
pub const HEIGHT: (f32, f32, f32) = (4.0, 6.0, 9.0);
/// La coupure entre deux chapitres.
const CUT: f32 = 3.0;
/// L'arrondi d'un bord de coupure : à peine cassé.
const CUT_RADIUS: f32 = 1.0;
/// D'un chapitre à son voisin, l'épaisseur passe en douceur sur cette distance.
const BLEND: f32 = 12.0;
/// La poignée : sous le pointeur, tenue.
const THUMB: (f32, f32) = (14.0, 18.0);

/// Ce que le trait montre. Les parts vont de 0 à 1.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Track {
    pub progress: f32,
    pub buffered: f32,
    /// Les coupures des chapitres.
    pub notches: Vec<f32>,
    /// Le pointeur est dessus (0 à 1), et où il vise.
    pub lift: f32,
    pub aim: Option<f32>,
    /// La poignée est tenue (0 à 1).
    pub held: f32,
}

/// Ce qu'un morceau dit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Left,
    Loaded,
    Aimed,
    Played,
}

impl Tone {
    /// L'opacité du blanc, posée sur ce qui est dessous.
    fn alpha(self) -> f32 {
        match self {
            Self::Left => 0.26,
            Self::Loaded => 0.2,
            Self::Aimed => 0.4,
            Self::Played => 1.0,
        }
    }
}

/// Un morceau du trait, en points depuis son bord gauche ; ses arrondis, à gauche et à droite.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piece {
    pub from: f32,
    pub to: f32,
    pub height: f32,
    pub round: (f32, f32),
    pub tone: Tone,
}

fn mix(from: f32, to: f32, level: f32) -> f32 {
    from + (to - from) * level.clamp(0.0, 1.0)
}

/// L'épaisseur du chapitre qui va de `from` à `to`.
fn height(track: &Track, from: f32, to: f32, width: f32) -> f32 {
    let near = match track.aim {
        // Sans chapitre, il n'y en a pas un à distinguer : tout le trait prend l'épaisseur du milieu.
        Some(aim) if !track.notches.is_empty() => {
            let inside = (aim * width - from).min(to - aim * width);
            0.5 + inside / (2.0 * BLEND)
        }
        _ => 0.35,
    };
    mix(HEIGHT.0, mix(HEIGHT.1, HEIGHT.2, near), track.lift)
}

/// Les morceaux, du fond vers le devant, sur un trait large de `width`.
pub fn pieces(track: &Track, width: f32) -> Vec<Piece> {
    let mut out = Vec::new();
    let share = |value: f32| value.clamp(0.0, 1.0) * width;
    // Tout est chargé : plus rien à dire, ce qui reste se tait.
    let loaded = if track.buffered < 0.995 { track.buffered } else { 0.0 };
    let (played, loaded) = (share(track.progress), share(loaded));
    let aimed = track.aim.filter(|_| track.lift > 0.0).map_or(0.0, share);
    let edges: Vec<f32> = std::iter::once(0.0)
        .chain(track.notches.iter().map(|at| share(*at)))
        .chain([width])
        .collect();
    for (rank, pair) in edges.windows(2).enumerate() {
        let (first, last) = (rank == 0, rank + 2 == edges.len());
        let from = pair[0] + if first { 0.0 } else { CUT / 2.0 };
        let to = pair[1] - if last { 0.0 } else { CUT / 2.0 };
        if to <= from {
            continue;
        }
        let height = height(track, from, to, width);
        let cap = height / 2.0;
        let round = |outer: bool| if outer { cap } else { CUT_RADIUS };
        let mut lay = |tone: Tone, start: f32, end: f32| {
            let (start, end) = (start.max(from), end.min(to));
            if end - start <= 0.25 {
                return;
            }
            let left = if start <= from { round(first) } else { 0.0 };
            let right = if end >= to { round(last) } else { 0.0 };
            out.push(Piece {
                from: start,
                to: end,
                height,
                round: (left, right),
                tone,
            });
        };
        lay(Tone::Left, from, to);
        lay(Tone::Loaded, played, loaded);
        lay(Tone::Aimed, played, aimed);
        lay(Tone::Played, 0.0, played);
    }
    out
}

fn soft(alpha: f32, blur: f32) -> BoxShadow {
    BoxShadow {
        color: hex_alpha(0x000000, alpha).into(),
        offset: point(px(0.0), px(1.0)),
        blur_radius: px(blur),
        spread_radius: px(0.0),
        inset: false,
    }
}

/// Peint le trait au milieu de `bounds`.
pub fn paint(track: &Track, bounds: Bounds<Pixels>, window: &mut Window, _: &mut App) {
    let width = f32::from(bounds.size.width);
    let middle = bounds.center().y;
    let pieces = pieces(track, width);
    let whole = |from: f32, to: f32, height: f32| {
        Bounds::new(
            point(bounds.origin.x + px(from), middle - px(height / 2.0)),
            size(px(to - from), px(height)),
        )
    };
    let tall = mix(HEIGHT.0, HEIGHT.1, track.lift);
    window.paint_drop_shadows(whole(0.0, width, tall), Corners::all(px(tall / 2.0)), &[soft(0.4, 5.0)]);
    let level = track.lift.clamp(0.0, 1.0);
    for piece in pieces {
        // Ce qu'on vise paraît et s'en va avec l'épaisseur.
        let seen = if piece.tone == Tone::Aimed { level } else { 1.0 };
        let corners = Corners {
            top_left: px(piece.round.0),
            bottom_left: px(piece.round.0),
            top_right: px(piece.round.1),
            bottom_right: px(piece.round.1),
        };
        let ink = hex_alpha(0xFFFFFF, piece.tone.alpha() * seen);
        window.paint_quad(fill(whole(piece.from, piece.to, piece.height), ink).corner_radii(corners));
    }
    if level > 0.01 {
        // Elle naît du trait, de son épaisseur : elle ne surgit pas de rien.
        let side = mix(HEIGHT.0, mix(THUMB.0, THUMB.1, track.held), level);
        let at = track.progress.clamp(0.0, 1.0) * width;
        let thumb = Bounds::centered_at(point(bounds.origin.x + px(at), middle), size(px(side), px(side)));
        let corners = Corners::all(px(side / 2.0));
        window.paint_drop_shadows(thumb, corners, &[soft(0.45 * level, 6.0)]);
        window.paint_quad(fill(thumb, hex_alpha(0xFFFFFF, level)).corner_radii(corners));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seen(track: &Track, tone: Tone) -> Vec<(f32, f32)> {
        let pieces = pieces(track, 1000.0);
        pieces
            .iter()
            .filter(|piece| piece.tone == tone)
            .map(|piece| (piece.from, piece.to))
            .collect()
    }

    #[test]
    fn a_plain_film_is_one_thin_line() {
        let track = Track {
            progress: 0.4,
            buffered: 0.6,
            ..Track::default()
        };
        assert_eq!(seen(&track, Tone::Left), vec![(0.0, 1000.0)]);
        assert_eq!(seen(&track, Tone::Played), vec![(0.0, 400.0)]);
        assert_eq!(seen(&track, Tone::Loaded), vec![(400.0, 600.0)]);
        assert!(seen(&track, Tone::Aimed).is_empty());
        let pieces = pieces(&track, 1000.0);
        assert!(pieces.iter().all(|piece| piece.height == HEIGHT.0));
        // Ses deux bouts sont ronds ; ce qui est lu finit droit, là où le reste commence.
        assert_eq!(pieces[0].round, (2.0, 2.0));
        assert_eq!(pieces.last().unwrap().round, (2.0, 0.0));
    }

    #[test]
    fn a_film_entirely_loaded_says_nothing_more() {
        let track = Track {
            progress: 0.4,
            buffered: 1.0,
            ..Track::default()
        };
        assert!(seen(&track, Tone::Loaded).is_empty());
    }

    #[test]
    fn the_chapters_cut_every_layer_at_the_same_place() {
        let track = Track {
            progress: 0.5,
            notches: vec![0.25, 0.75],
            ..Track::default()
        };
        assert_eq!(
            seen(&track, Tone::Left),
            vec![(0.0, 248.5), (251.5, 748.5), (751.5, 1000.0)]
        );
        assert_eq!(seen(&track, Tone::Played), vec![(0.0, 248.5), (251.5, 500.0)]);
    }

    #[test]
    fn the_aimed_chapter_stands_out_and_its_neighbour_follows_without_a_jump() {
        let at = |aim: f32| {
            let track = Track {
                notches: vec![0.5],
                lift: 1.0,
                aim: Some(aim),
                ..Track::default()
            };
            let heights: Vec<f32> = pieces(&track, 1000.0)
                .iter()
                .filter(|piece| piece.tone == Tone::Left)
                .map(|piece| piece.height)
                .collect();
            (heights[0], heights[1])
        };
        assert_eq!(at(0.2), (HEIGHT.2, HEIGHT.1));
        assert_eq!(at(0.8), (HEIGHT.1, HEIGHT.2));
        let mut last = at(0.48);
        for step in 1..=80 {
            let next = at(0.48 + step as f32 * 0.0005);
            assert!((next.0 - last.0).abs() < 0.2 && (next.1 - last.1).abs() < 0.2);
            last = next;
        }
    }

    #[test]
    fn the_aim_shows_only_what_is_ahead_and_only_under_the_pointer() {
        let track = |lift: f32, aim: f32| Track {
            progress: 0.4,
            lift,
            aim: Some(aim),
            ..Track::default()
        };
        assert_eq!(seen(&track(1.0, 0.7), Tone::Aimed), vec![(400.0, 700.0)]);
        assert!(seen(&track(1.0, 0.2), Tone::Aimed).is_empty());
        assert!(seen(&track(0.0, 0.7), Tone::Aimed).is_empty());
    }

    #[test]
    fn the_ends_never_overflow() {
        for (progress, buffered) in [(0.0, 0.0), (1.0, 1.0), (1.4, 2.0), (-0.2, 0.1)] {
            let track = Track {
                progress,
                buffered,
                ..Track::default()
            };
            assert!(
                pieces(&track, 1000.0)
                    .iter()
                    .all(|piece| piece.from >= 0.0 && piece.to <= 1000.0)
            );
        }
    }
}
