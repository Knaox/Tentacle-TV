//! Un écart de GPUI avec le CSS, corrigé ici : le flou d'une ombre. GPUI prend son `blur_radius` pour
//! l'écart-type de la gaussienne, le CSS pour le DOUBLE (`blur = 2σ`) — une ombre du thème passée telle
//! quelle bave deux fois trop.
use gpui::{BoxShadow, point, px};
use tentacle_gpui_kit::theme::ShadowLayer;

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

#[cfg(test)]
mod tests {
    use tentacle_gpui_kit::theme;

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
}
