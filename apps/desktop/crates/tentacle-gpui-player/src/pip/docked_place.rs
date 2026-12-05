//! La place de la carte ancrée sous Linux — règles pures (`docked.rs` en dit le pourquoi) : par
//! axe, l'écart au bord de la zone le plus proche. La carte se pose où la main la lâche, suit ce
//! bord quand la fenêtre change, et n'est repoussée que si elle n'y tient plus.
#![cfg_attr(not(target_os = "linux"), allow(dead_code))]

use super::super::rules::Box2;
use super::clamp;

/// La place sur UN axe : l'écart, en points, au bord le plus proche de la zone (marge ôtée) ;
/// `end` : le bord droit (ou bas).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Edge {
    pub end: bool,
    pub gap: f64,
}

/// La place de la carte, retenue telle que la main l'a lâchée.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub x: Edge,
    pub y: Edge,
}

impl Default for Place {
    /// Jamais déplacée : en bas à droite, le coin de la référence.
    fn default() -> Self {
        let corner = Edge { end: true, gap: 0.0 };
        Self { x: corner, y: corner }
    }
}

impl Place {
    /// Le coin qui TIENT la carte (`(à droite, en bas)`) : le PiP qui grandit le garde immobile,
    /// ses bords d'en face se tirent.
    pub fn held(self) -> (bool, bool) {
        (self.x.end, self.y.end)
    }
}

/// Un axe : la carte de taille `size` commence en `at`, la zone va de `start` sur `length`.
fn edge_of(at: f64, size: f64, start: f64, length: f64, margin: f64) -> Edge {
    let before = at - (start + margin);
    let after = (start + length - margin) - (at + size);
    if after < before {
        Edge {
            end: true,
            gap: after.max(0.0).round(),
        }
    } else {
        Edge {
            end: false,
            gap: before.max(0.0).round(),
        }
    }
}

fn along(edge: Edge, size: f64, start: f64, length: f64, margin: f64) -> f64 {
    match edge.end {
        true => start + length - margin - size - edge.gap,
        false => start + margin + edge.gap,
    }
}

/// La place que dit le coin haut-gauche `at` d'une carte de taille `card` posée dans `zone`.
pub fn place_of(zone: &Box2, card: (f64, f64), margin: f64, at: (f64, f64)) -> Place {
    Place {
        x: edge_of(at.0, card.0, zone.x, zone.width, margin),
        y: edge_of(at.1, card.1, zone.y, zone.height, margin),
    }
}

/// Le coin haut-gauche d'une carte de taille `card` à la place `place` : à son écart du bord
/// qu'elle tient, puis gardée dans la zone (`clamp`) — repoussée seulement si elle n'y tient plus.
pub fn origin_at(zone: &Box2, card: (f64, f64), margin: f64, place: Place) -> (f64, f64) {
    let wanted = (
        along(place.x, card.0, zone.x, zone.width, margin),
        along(place.y, card.1, zone.y, zone.height, margin),
    );
    clamp(zone, card, margin, wanted)
}

/// Une vidéo de taille `video` ramenée à `room` (la zone moins les marges et le cadre), au même
/// ratio : la carte ne déborde jamais de la page, même d'une fenêtre plus petite que la plus
/// petite carte (le minimum des boutons cède devant la page).
pub fn fit(room: (f64, f64), video: (f64, f64)) -> (f64, f64) {
    if video.0 <= 0.0 || video.1 <= 0.0 {
        return video;
    }
    let k = (room.0.max(1.0) / video.0).min(room.1.max(1.0) / video.1).min(1.0);
    if k >= 1.0 {
        return video;
    }
    ((video.0 * k).floor().max(1.0), (video.1 * k).floor().max(1.0))
}

/// `"r24,b0"` : le bord tenu (`l`/`r`, `t`/`b`) et l'écart en points entiers.
pub(super) fn stored(place: Place) -> String {
    let side = |edge: Edge, start: char, end: char| {
        let letter = if edge.end { end } else { start };
        format!("{letter}{}", edge.gap.max(0.0).round() as i64)
    };
    format!("{},{}", side(place.x, 'l', 'r'), side(place.y, 't', 'b'))
}

pub(super) fn parse(raw: Option<&str>) -> Option<Place> {
    let (x, y) = raw?.trim().split_once(',')?;
    let edge = |text: &str, start: char, end: char| {
        let text = text.trim();
        let letter = text.chars().next()?;
        let gap = text[letter.len_utf8()..].parse::<f64>().ok()?;
        let end = match letter {
            l if l == start => false,
            l if l == end => true,
            _ => return None,
        };
        (gap.is_finite() && gap >= 0.0).then_some(Edge { end, gap })
    };
    Some(Place {
        x: edge(x, 'l', 'r')?,
        y: edge(y, 't', 'b')?,
    })
}
