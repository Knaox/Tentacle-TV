//! Deux écarts de GPUI avec le CSS, corrigés ici (demandés au kit, `besoins/socle.md`) :
//! - le flou d'une ombre : GPUI prend son `blur_radius` pour l'écart-type de la gaussienne, le CSS
//!   pour le DOUBLE (`blur = 2σ`) — une ombre du thème passée telle quelle bave deux fois trop ;
//! - l'opacité d'un élément : GPUI l'applique à CHAQUE tracé (le fond, puis le texte par-dessus),
//!   le CSS au groupe déjà composé — un bouton désactivé y perdait son libellé.
use gpui::{BoxShadow, Rgba, point, px};
use tentacle_gpui_kit::theme::{self, ShadowLayer};

/// Les couches d'un `box-shadow` du thème, au flou du CSS. Le CSS liste la couche du dessus en
/// premier ; GPUI peint dans l'ordre donné.
pub fn css_shadow(layers: &[ShadowLayer]) -> Vec<BoxShadow> {
    layers
        .iter()
        .rev()
        .map(|layer| BoxShadow {
            color: layer.color.into(),
            offset: point(px(layer.x), px(layer.y)),
            blur_radius: px(layer.blur / 2.0),
            spread_radius: px(layer.spread),
            inset: layer.inset,
        })
        .collect()
}

/// `over` à l'opacité `alpha` posé sur `under` (opaque) : la couleur résultante, opaque.
pub fn blend(over: Rgba, under: Rgba, alpha: f32) -> Rgba {
    let a = (over.a * alpha).clamp(0.0, 1.0);
    Rgba {
        r: over.r * a + under.r * (1.0 - a),
        g: over.g * a + under.g * (1.0 - a),
        b: over.b * a + under.b * (1.0 - a),
        a: 1.0,
    }
}

/// Le fond d'une carte d'avant connexion, composé sur la page (`--glass-tint-strong` sur
/// `--surface-0`) : ce qu'il y a derrière un bouton de la carte.
pub fn card_backdrop() -> Rgba {
    let p = theme::palette();
    blend(p.glass_tint_strong, p.surface_0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_css_blur_is_twice_the_gaussian_deviation() {
        let layer = ShadowLayer {
            x: 0.0,
            y: 24.0,
            blur: 60.0,
            spread: -20.0,
            color: theme::hex_alpha(0, 0.9),
            inset: false,
        };
        let shadow = css_shadow(&[layer]);
        assert_eq!(shadow[0].blur_radius, px(30.0));
        assert_eq!(shadow[0].spread_radius, px(-20.0));
    }

    #[test]
    fn a_group_opacity_keeps_the_label_readable() {
        let (ink, card) = (theme::hex(0x131315), theme::hex(0x121214));
        // Un libellé d'encre sur une carte d'encre : à 45 % du GROUPE, il reste d'encre.
        let label = blend(ink, card, 0.45);
        assert!((label.r - ink.r).abs() < 0.01 && label.a == 1.0);
    }
}
