//! LE PLATEAU TIENT TOUJOURS SUR SON AFFICHE : il se resserre, puis passe sur deux lignes quand il déborderait — cinq
//! ronds ne tiennent pas de front sur une affiche « Compacte » (113 points à 1440, 103 dans la plus petite fenêtre).
use gpui::{Div, Styled, px};

use super::tray::{TRAY_GAP, TraySize};

/// Jamais sous 24 points par rond.
const TIGHTEST: f32 = 24.0 / 28.0;

/// La taille d'un plateau : son échelle, et sa largeur s'il prend deux lignes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct TrayFit {
    pub scale: f32,
    lines: Option<f32>,
}

/// Ce que `count` ronds prennent de front, à l'échelle 1.
#[allow(clippy::cast_precision_loss)]
fn across(count: usize) -> f32 {
    let count = count.max(1) as f32;
    count * TraySize::Sm.button() + (count - 1.0) * TRAY_GAP
}

/// Le plateau de `count` ronds sur une affiche de `width`. PUR.
pub(super) fn tray_fit(width: f32, count: usize) -> TrayFit {
    let room = width - 12.0;
    let one = (room / across(count)).clamp(TIGHTEST, 1.0);
    if across(count) * one <= width - 4.0 {
        return TrayFit {
            scale: one,
            lines: None,
        };
    }
    let half = across(count.div_ceil(2));
    let scale = (room / half).clamp(TIGHTEST, 1.0);
    TrayFit {
        scale,
        lines: Some(half * scale + 0.5),
    }
}

impl TrayFit {
    /// Le plateau, sur ses lignes.
    pub(super) fn lay(self, tray: Div) -> Div {
        match self.lines {
            Some(width) => tray.max_w(px(width)).flex_wrap().justify_center(),
            None => tray,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_narrow_poster_tightens_its_tray() {
        assert_eq!(
            tray_fit(178.0, 4),
            TrayFit {
                scale: 1.0,
                lines: None
            }
        );
        // Cinq ronds sur l'affiche normale d'une petite fenêtre : de front, resserrés.
        for width in [149.0, 150.0] {
            let tight = tray_fit(width, 5);
            assert!(
                (TIGHTEST..1.0).contains(&tight.scale) && tight.lines.is_none(),
                "{width}"
            );
        }
    }

    #[test]
    fn it_never_leaves_its_poster() {
        for width in 100..=320_u16 {
            for count in 1..=5 {
                let fit = tray_fit(f32::from(width), count);
                let taken = fit.lines.unwrap_or(across(count) * fit.scale);
                assert!(taken <= f32::from(width) - 4.0, "{count} ronds sur {width} : {taken}");
            }
        }
        // Trois puis deux, à leur pleine taille.
        let two = tray_fit(113.0, 5);
        assert_eq!((two.scale, two.lines), (1.0, Some(94.5)));
    }
}
