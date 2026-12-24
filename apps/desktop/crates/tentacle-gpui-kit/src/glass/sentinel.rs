//! Les SENTINELLES : trois quads que la surface peint pour déclarer son verre dans la scène, et que
//! le rendu retouché retire toujours. Le CONTRAT est celui de
//! `apps/desktop/vendor/gpui-pre-apple/src/metal_renderer/glass_split.rs` — mêmes constantes, copiées
//! ici parce que le kit ne voit pas le rendu (un essai de la coquille les compare).
use gpui::{BorderStyle, Bounds, Corners, Edges, Hsla, Pixels, Window, black, quad};

/// La teinte qui marque une sentinelle (comparée À L'IDENTIQUE).
pub const SENTINEL_HUE: f32 = 0.731_582_4;
/// La saturation de chaque rôle.
pub const SENTINEL_START: f32 = 0.25;
pub const SENTINEL_HABIT: f32 = 0.5;
pub const SENTINEL_END: f32 = 0.75;
/// L'identifiant tient dans la luminosité : `id / 2^24`.
pub const SENTINEL_ID_SCALE: f32 = 16_777_216.0;

/// Le rôle d'une sentinelle : avant l'habit, entre l'habit et le contenu, après le contenu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mark {
    Start,
    Habit,
    End,
}

/// La couleur de bordure d'une sentinelle ; son alpha porte l'opacité de la surface.
pub(super) fn color(mark: Mark, id: u32, opacity: f32) -> Hsla {
    let s = match mark {
        Mark::Start => SENTINEL_START,
        Mark::Habit => SENTINEL_HABIT,
        Mark::End => SENTINEL_END,
    };
    Hsla {
        h: SENTINEL_HUE,
        s,
        l: (id & 0x00FF_FFFF) as f32 / SENTINEL_ID_SCALE,
        a: opacity.clamp(0.0, 1.0),
    }
}

/// Peint une sentinelle à la boîte du verre. Le fond est OPAQUE (un quad à fond transparent serait
/// découpé en bandes par GPUI) ; le rendu la retire avant de dessiner, elle ne se voit jamais. `appearing` : le verre
/// paraît, son habit reste dessous (la marque en POINTILLÉS, comme `SceneMarks`).
pub(super) fn paint(
    window: &mut Window,
    mark: Mark,
    id: u32,
    bounds: Bounds<Pixels>,
    radius: Pixels,
    opacity: f32,
    appearing: bool,
) {
    let style = if appearing {
        BorderStyle::Dashed
    } else {
        BorderStyle::Solid
    };
    window.paint_quad(quad(
        bounds,
        Corners::all(radius),
        black(),
        Edges::default(),
        color(mark, id, opacity),
        style,
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifiant_lu_a_l_identique() {
        for id in [1u32, 2, 4095, 0x00AB_CDEF, 0x00FF_FFFF] {
            let l = color(Mark::Habit, id, 1.0).l;
            assert_eq!((l * SENTINEL_ID_SCALE).round() as u32, id);
        }
    }

    #[test]
    fn roles_distincts_et_teinte_marquee() {
        let start = color(Mark::Start, 7, 0.5);
        assert_eq!(start.h, SENTINEL_HUE);
        assert_eq!(start.s, SENTINEL_START);
        assert_eq!(start.a, 0.5);
        assert_ne!(color(Mark::Habit, 7, 1.0).s, color(Mark::End, 7, 1.0).s);
    }
}
