//! TENTACLE (retouche n° 1) — les ENCRES du contenu d'une surface selon son ton.
//!
//! La référence redéfinit, sous le ton MESURÉ d'une surface (`lgLegibility.css`), les encres de son
//! contenu : `--text-primary` devient `--lg-glyph-on-dark` (ou `-on-light`), les secondaires
//! `--lg-glyph-on-*-secondary`, `--status-error-fg` `--lg-danger-on-*`. Le contenu de GPUI a déjà
//! ses couleurs quand la surface est mesurée : la coquille donne une table (encre du thème → encre
//! du ton) et le rendu l'applique aux GLYPHES (texte, icônes) du contenu de la surface — jamais aux
//! fonds. Les encres du thème ne diffèrent souvent que par leur alpha (1 ; 0,74 ; 0,55 ; 0,5) : on
//! compare teinte, saturation et luminosité à l'identique, l'alpha à l'opacité de la surface près.
use gpui::{Bounds, Hsla, ScaledPixels};

use super::LiveGlass;

/// Une table d'encres : (encre du thème, encre du ton).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct InkMap {
    pub entries: Vec<(Hsla, Hsla)>,
}

impl InkMap {
    /// L'encre substituée d'un glyphe, sa surface étant à l'opacité `opacity`.
    pub fn map(&self, color: Hsla, opacity: f32) -> Option<Hsla> {
        if opacity <= 0.0 || color.a <= 0.0 {
            return None;
        }
        let observed = color.a / opacity;
        let mut best: Option<(f32, Hsla, Hsla)> = None;
        for (from, to) in &self.entries {
            if from.h == color.h && from.s == color.s && from.l == color.l {
                let distance = (from.a - observed).abs();
                if best.is_none_or(|(d, _, _)| distance < d) {
                    best = Some((distance, *from, *to));
                }
            }
        }
        let (distance, from, to) = best?;
        (distance < 0.06 && from.a > 0.0).then(|| Hsla {
            a: (to.a * color.a / from.a).min(1.0),
            ..to
        })
    }
}

/// Le verre (dans `live`) dont cette primitive est le CONTENU, au niveau `level`.
pub(crate) fn owner(live: &[LiveGlass], level: u8, order: u32, bounds: &Bounds<ScaledPixels>) -> Option<usize> {
    live.iter()
        .enumerate()
        .filter(|(_, g)| {
            g.level == level && order > g.region.habit && order < g.region.end && bounds.intersects(&g.region.bounds)
        })
        .max_by_key(|(_, g)| g.region.start)
        .map(|(index, _)| index)
}

/// Les encres de ce contenu, par verre (`inks[i]` pour `live[i]`).
pub(crate) struct Inks<'a> {
    pub live: &'a [LiveGlass],
    pub maps: &'a [Option<InkMap>],
}

impl Inks<'_> {
    /// Recolore un glyphe du niveau `level` s'il est le contenu d'un verre qui a une table.
    pub(crate) fn recolor(&self, level: u8, order: u32, bounds: &Bounds<ScaledPixels>, color: &mut Hsla) {
        let Some(index) = owner(self.live, level, order, bounds) else {
            return;
        };
        let Some(Some(map)) = self.maps.get(index) else {
            return;
        };
        if let Some(mapped) = map.map(*color, self.live[index].region.opacity) {
            *color = mapped;
        }
    }
}
