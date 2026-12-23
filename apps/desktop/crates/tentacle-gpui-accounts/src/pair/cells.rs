//! LE CODE EN GRANDES CASES (`32-jumeler`) : une case par signe, groupées comme on le lit — quatre, trois
//! et trois, quatre et quatre, et les douze signes du code de provisionnement en trois fois quatre. La
//! taille se calcule pour la place : le plus long tient entier dans la plus petite fenêtre.
use gpui::{Div, ParentElement, Pixels, Styled, div, prelude::*, px};
use tentacle_gpui_kit::theme::{self, TextScale, TextScaleExt};

/// `width: clamp(60px, 10vw, 132px); aspect-ratio: .82`.
const WIDEST: f32 = 132.0;
const RATIO: f32 = 0.82;

/// Ce que disent les cases.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mood {
    /// On tape : la case suivante est cernée.
    Typing,
    /// Le code part.
    Busy,
    /// Refusé.
    Wrong,
    /// Un code qu'on lit, pas qu'on tape.
    Shown,
}

/// Les mesures des cases, en points.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Metrics {
    width: f32,
    gap: f32,
    /// L'écart de plus entre deux groupes.
    pause: f32,
}

/// Combien de signes par groupe.
fn group(length: usize) -> usize {
    if length == 6 { 3 } else { 4 }
}

/// PUR.
fn metrics(length: usize, room: f32, viewport: f32) -> Metrics {
    let (gap, pause) = if length > 8 { (7.0, 13.0) } else { (12.0, 20.0) };
    let pauses = (length.max(1) - 1) / group(length);
    let free = room - gap * (length.max(1) - 1) as f32 - pause * pauses as f32;
    Metrics {
        width: (free / length.max(1) as f32)
            .min((viewport * 0.1).clamp(60.0, WIDEST))
            .max(18.0)
            .floor(),
        gap,
        pause,
    }
}

/// Les cases de `code`, sur `length` signes, dans `room` points.
pub(super) fn cells(code: &str, length: usize, mood: Mood, room: Pixels, viewport: Pixels) -> Div {
    let p = theme::palette();
    let m = metrics(length, f32::from(room), f32::from(viewport));
    let typed: Vec<char> = code.chars().collect();
    let corners = px((m.width * 0.16).clamp(8.0, 20.0));
    let digit = px((m.width * 0.74).round());
    let scale = TextScale {
        size: digit,
        line_height: digit,
        weight: Some(theme::WEIGHT_EXTRABOLD),
        display: true,
        tracking_em: 0.0,
    };
    div()
        .flex()
        .flex_none()
        .gap(px(m.gap))
        .when(mood == Mood::Busy, |row| row.opacity(0.5))
        .children((0..length).map(|index| {
            let sign = typed.get(index).copied();
            let next = mood == Mood::Typing && index == typed.len();
            div()
                .when(index > 0 && index.is_multiple_of(group(length)), |cell| {
                    cell.ml(px(m.pause))
                })
                .w(px(m.width))
                .h(px((m.width / RATIO).round()))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded(corners)
                .map(|cell| match mood {
                    Mood::Wrong => cell.bg(p.status_error_bg).border_2().border_color(p.status_error_fg),
                    _ if next => cell.bg(p.accent_soft).border_3().border_color(p.accent),
                    Mood::Shown => cell.bg(p.fill_subtle),
                    _ => cell.bg(p.surface_1),
                })
                .text_scale(scale)
                .text_color(p.text_primary)
                .children(sign.map(String::from))
        }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn total(length: usize, room: f32, viewport: f32) -> f32 {
        let m = metrics(length, room, viewport);
        let pauses = (length - 1) / group(length);
        m.width * length as f32 + m.gap * (length - 1) as f32 + m.pause * pauses as f32
    }

    #[test]
    fn every_code_fits_from_four_signs_to_twelve() {
        for (room, viewport) in [(776.0, 960.0), (1104.0, 1440.0), (520.0, 960.0)] {
            for length in [4, 6, 8, 12] {
                assert!(
                    total(length, room, viewport) <= room + 0.1,
                    "{length} signes dans {room}"
                );
            }
        }
    }

    #[test]
    fn the_twelve_signs_of_the_provisioning_code_stay_large() {
        assert!(metrics(12, 720.0, 960.0).width >= 48.0);
        assert_eq!(metrics(4, 1104.0, 1440.0).width, WIDEST);
        assert_eq!((group(6), group(8), group(12)), (3, 4, 4));
    }
}
