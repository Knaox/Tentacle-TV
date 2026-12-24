//! TENTACLE (retouche n° 1) — les ENCRES du contenu d'une surface selon son ton.
//!
//! La référence redéfinit, sous le ton MESURÉ d'une surface (`lgLegibility.css`), les encres de son
//! contenu : `--text-primary` devient `--lg-glyph-on-dark` (ou `-on-light`), les secondaires
//! `--lg-glyph-on-*-secondary`, `--status-error-fg` `--lg-danger-on-*`. Le contenu de GPUI a déjà
//! ses couleurs quand la surface est mesurée : la coquille donne une table (encre du thème → encre
//! du ton) et le rendu l'applique aux GLYPHES (texte, icônes) du contenu de la surface — jamais aux
//! fonds. Les encres du thème ne diffèrent souvent que par leur alpha (1 ; 0,74 ; 0,55 ; 0,5) : on
//! compare teinte, saturation et luminosité à l'identique, l'alpha à l'opacité de la surface près.
use gpui::Hsla;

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

/// Les encres de ce contenu, par verre (`inks[i]` pour `live[i]`).
pub(crate) struct Inks<'a> {
    pub live: &'a [LiveGlass],
    pub maps: &'a [Option<InkMap>],
}

impl Inks<'_> {
    /// Recolore un glyphe du contenu de `live[index]`, si ce verre a une table.
    pub(crate) fn recolor(&self, index: usize, color: &mut Hsla) {
        let (Some(Some(map)), Some(glass)) = (self.maps.get(index), self.live.get(index)) else {
            return;
        };
        // Un verre qui paraît : son contenu est déjà fondu (`join`), pas son élément.
        let opacity = if glass.region.joining { 1.0 } else { glass.region.opacity };
        if let Some(mapped) = map.map(*color, opacity) {
            *color = mapped;
        }
    }
}
