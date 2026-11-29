//! Le zoom CONTINU d'une image (F-4) — le travelling de la bannière sans à-coup.
//!
//! GPUI peint une image zoomée par une DÉCOUPE de sa case d'atlas en texels ENTIERS
//! (`Window::paint_image`) : la découpe ne peut avancer que d'un texel à la fois, sur chaque axe
//! (D-22, `texel_zoom`). Sur le fond de la bannière, chaque bord avançait donc par paliers — mesuré
//! au banc : ~0,75 pixel toutes les ~220 ms en hauteur, les « micro-saccades » de Damien. CEF fait
//! une échelle du compositeur, échantillonnée en bilinéaire, continue.
//!
//! Ici la découpe idéale retire, sur chaque axe, un nombre RÉEL de texels de chaque côté : on peint
//! les QUATRE découpes entières qui l'encadrent (texel inférieur ou supérieur en largeur, de même en
//! hauteur), l'une sur l'autre, à des opacités qui redonnent les poids bilinéaires des deux parts
//! fractionnaires. Le mélange d'échantillonnages décalés d'un texel est l'interpolation linéaire
//! entre eux : chaque bord avance continûment, le centre ne bouge pas.

/// Une couche : le zoom de chaque axe (largeur, hauteur) et son opacité, posée par-dessus les
/// précédentes.
pub type GlideLayer = ((f32, f32), f32);

/// Les découpes d'un zoom, dans l'ordre de peinture ; la première est pleine.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glide {
    pub layers: [GlideLayer; 4],
}

/// Sous cette opacité, une couche ne se peint pas (elle ne changerait aucun pixel).
pub const INVISIBLE: f32 = 0.002;

/// Le zoom qui retire exactement `side` texels entiers de chaque côté d'un axe de `texels`.
fn zoom_of(side: f32, texels: f32) -> f32 {
    texels / (texels - 2.0 * side).max(1.0)
}

/// Sur un axe de `texels` : le nombre entier de texels retirés de chaque côté par la découpe du
/// dessous, et la part fractionnaire qui reste.
fn axis(zoom: f32, texels: f32) -> (f32, f32) {
    let side = (texels - texels / zoom) / 2.0;
    (side.floor(), side - side.floor())
}

/// Les découpes d'un `zoom` sur une image de `texels` (largeur, hauteur). `None` : sans zoom, ou
/// image trop petite — une seule couche, comme avant.
pub fn glide(zoom: f32, texels: (f32, f32)) -> Option<Glide> {
    let (width, height) = texels;
    if zoom <= 1.0 || width < 4.0 || height < 4.0 {
        return None;
    }
    let ((x, fx), (y, fy)) = (axis(zoom, width), axis(zoom, height));
    let cut = |dx: f32, dy: f32| (zoom_of(x + dx, width), zoom_of(y + dy, height));
    // Les poids bilinéaires des quatre découpes : (x, y), (x + 1, y), (x, y + 1), (x + 1, y + 1).
    let weights = [(1.0 - fx) * (1.0 - fy), fx * (1.0 - fy), (1.0 - fx) * fy, fx * fy];
    // Peintes l'une sur l'autre, la couche k à l'opacité w_k / (w_0 + … + w_k) donne exactement ces
    // poids (chaque couche suivante recouvre la somme des précédentes de sa propre opacité).
    let mut seen = 0.0;
    let mut opacity = [0.0; 4];
    for (index, weight) in weights.iter().enumerate() {
        seen += weight;
        opacity[index] = if seen > 0.0 { weight / seen } else { 0.0 };
    }
    opacity[0] = 1.0;
    Some(Glide {
        layers: [
            (cut(0.0, 0.0), opacity[0]),
            (cut(1.0, 0.0), opacity[1]),
            (cut(0.0, 1.0), opacity[2]),
            (cut(1.0, 1.0), opacity[3]),
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::glide;

    /// Ce que GPUI garde de la case pour ce zoom : l'origine en texels entiers.
    fn origin(zoom: f32, texels: f32) -> f32 {
        ((1.0 - 1.0 / zoom) / 2.0 * texels).round()
    }

    /// Le bord (largeur, hauteur) du mélange : chaque couche recouvre les précédentes de son opacité.
    fn mixed_edge(zoom: f32, texels: (f32, f32)) -> (f32, f32) {
        let Some(g) = glide(zoom, texels) else {
            return (0.0, 0.0);
        };
        g.layers.iter().fold((0.0, 0.0), |(x, y), ((zx, zy), alpha)| {
            (
                x * (1.0 - alpha) + origin(*zx, texels.0) * alpha,
                y * (1.0 - alpha) + origin(*zy, texels.1) * alpha,
            )
        })
    }

    #[test]
    fn both_edges_land_on_the_ideal_cut() {
        let texels = (2752.0, 1368.0);
        for step in 1..=480 {
            let zoom = 1.0 + 0.06 * step as f32 / 480.0;
            let (x, y) = mixed_edge(zoom, texels);
            let ideal = |t: f32| (t - t / zoom) / 2.0;
            assert!(
                (x - ideal(texels.0)).abs() < 2e-2,
                "palier {step} : largeur {x} pour {}",
                ideal(texels.0)
            );
            assert!(
                (y - ideal(texels.1)).abs() < 2e-2,
                "palier {step} : hauteur {y} pour {}",
                ideal(texels.1)
            );
        }
    }

    #[test]
    fn the_edges_never_go_back() {
        let texels = (1920.0, 800.0);
        let mut last = (0.0, 0.0);
        for step in 0..=960 {
            let edge = mixed_edge(1.0 + 0.12 * step as f32 / 960.0, texels);
            assert!(
                edge.0 + 1e-3 >= last.0 && edge.1 + 1e-3 >= last.1,
                "palier {step} : {edge:?} < {last:?}"
            );
            last = edge;
        }
    }

    #[test]
    fn without_zoom_nothing_changes() {
        assert_eq!(glide(1.0, (1920.0, 800.0)), None);
        assert_eq!(glide(1.2, (2.0, 2.0)), None);
    }
}
