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
//!
//! Juste pour une image OPAQUE : une image à moitié transparente (un halo flouté) gagnerait de la
//! couverture à chaque couche — elle ne zoome pas ainsi. Et l'opacité d'un fondu se donne aux couches
//! (`Glide::opacities`), jamais par un parent : GPUI n'a pas d'opacité de groupe (G-5).

/// Une couche : le zoom de chaque axe (largeur, hauteur) et son POIDS bilinéaire (la somme des
/// quatre vaut 1).
pub type GlideLayer = ((f32, f32), f32);

/// Les découpes d'un zoom, dans l'ordre de peinture.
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
    Some(Glide {
        layers: [
            (cut(0.0, 0.0), weights[0]),
            (cut(1.0, 0.0), weights[1]),
            (cut(0.0, 1.0), weights[2]),
            (cut(1.0, 1.0), weights[3]),
        ],
    })
}

impl Glide {
    /// L'opacité ABSOLUE de chaque couche pour une image à l'opacité `p` (1 : pleine). Peintes l'une sur
    /// l'autre, a_k = p·w_k / (1 − p·Σ_{j>k} w_j) donnent exactement p·Σ w_k·couche_k sur le fond
    /// laissé à 1 − p (chaque couche suivante recouvre les précédentes de sa propre opacité).
    pub fn opacities(&self, p: f32) -> [f32; 4] {
        let mut after = 0.0;
        let mut out = [0.0; 4];
        for index in (0..4).rev() {
            let rest = 1.0 - p * after;
            out[index] = if rest > 1e-6 {
                (p * self.layers[index].1 / rest).min(1.0)
            } else {
                0.0
            };
            after += self.layers[index].1;
        }
        out
    }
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
        g.layers
            .iter()
            .zip(g.opacities(1.0))
            .fold((0.0, 0.0), |(x, y), (((zx, zy), _), alpha)| {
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
    fn under_a_fade_the_stack_is_the_blend_at_that_opacity() {
        // Quatre couches de valeurs différentes sur un fond nul, l'image à l'opacité 0,4 : la pile vaut
        // 0,4 × le mélange bilinéaire et laisse le fond à 0,6 (avant : chaque couche sous un parent à
        // 0,4, la couverture dépassait 0,4 et variait avec les poids — le fond oscillait, G-5).
        let g = glide(1.031, (1920.0, 995.0)).expect("zoom");
        let values = [10.0, 200.0, 90.0, 255.0];
        let (mut color, mut cover) = (0.0, 0.0);
        for (alpha, value) in g.opacities(0.4).iter().zip(values) {
            color = color * (1.0 - alpha) + value * alpha;
            cover = cover * (1.0 - alpha) + alpha;
        }
        let blend: f32 = g.layers.iter().zip(values).map(|((_, w), v)| w * v).sum();
        assert!((cover - 0.4).abs() < 1e-4, "couverture {cover}");
        assert!((color - 0.4 * blend).abs() < 1e-2, "{color} pour {}", 0.4 * blend);
    }

    #[test]
    fn without_zoom_nothing_changes() {
        assert_eq!(glide(1.0, (1920.0, 800.0)), None);
        assert_eq!(glide(1.2, (2.0, 2.0)), None);
    }
}
