//! L'ENVOL de l'image sous Windows — règles pures, en pixels d'écran. Jusqu'à la 1.50.0 la FENÊTRE
//! PiP se déplaçait et changeait de taille image par image (`SetWindowPos` toutes les 16 ms) : à
//! chaque pas, GPUI refaisait sa chaîne d'échange, mpv la sienne (`d3d11-composition-size`), et le
//! compositeur montrait tantôt la fenêtre, tantôt l'image, à des tailles différentes — saccadé.
//! Désormais, comme sous Linux, c'est l'IMAGE qui vole : la couche DirectComposition passe dans une
//! fenêtre d'envol qui couvre les deux places (`stage`), et le compositeur l'anime lui-même — une
//! transformation (échelle et translation) dont chaque terme est un polynôme du temps (`cubic` :
//! l'ease-out cubique EST un polynôme de degré 3), évaluée par DWM à chaque rafraîchissement, sans
//! que le fil de l'interface y prenne part. Le tampon de mpv ne change pas pendant l'envol ; seule
//! son IMAGE vole (`clip` : les bandes noires du lecteur restent dehors).

use super::geometry::{ease_out_cubic, picture_in};
use super::rules::Box2;

/// Une transformation sans rotation, du repère du tampon à celui de la fenêtre d'envol :
/// `x' = x·sx + dx`, `y' = y·sy + dy`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Affine {
    pub sx: f64,
    pub sy: f64,
    pub dx: f64,
    pub dy: f64,
}

impl Affine {
    pub const IDENTITY: Self = Self {
        sx: 1.0,
        sy: 1.0,
        dx: 0.0,
        dy: 0.0,
    };

    /// Où tombe un rectangle du tampon.
    pub fn apply(&self, b: &Box2) -> Box2 {
        Box2 {
            x: b.x * self.sx + self.dx,
            y: b.y * self.sy + self.dy,
            width: b.width * self.sx,
            height: b.height * self.sy,
        }
    }
}

/// La transformation qui pose `picture` (l'image dans le tampon) exactement sur `shown` (à
/// l'écran), dans le repère d'origine `origin` (le coin de la fenêtre qui porte la couche).
pub fn fit(picture: &Box2, shown: &Box2, origin: (f64, f64)) -> Affine {
    let ratio = |to: f64, from: f64| if from >= 1.0 { to / from } else { 1.0 };
    let (sx, sy) = (ratio(shown.width, picture.width), ratio(shown.height, picture.height));
    Affine {
        sx,
        sy,
        dx: shown.x - origin.0 - picture.x * sx,
        dy: shown.y - origin.1 - picture.y * sy,
    }
}

/// L'image (sans bandes) dans un tampon de `buffer` pixels, au ratio `aspect`.
pub fn picture_of(buffer: (u32, u32), aspect: f64) -> Box2 {
    let whole = Box2 {
        x: 0.0,
        y: 0.0,
        width: f64::from(buffer.0),
        height: f64::from(buffer.1),
    };
    picture_in(&whole, aspect)
}

/// Le plan d'un envol, tout en pixels d'écran.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlightPlan {
    /// La fenêtre d'envol : l'enveloppe des deux places, aux pixels entiers (x, y, largeur, hauteur).
    pub stage: (i32, i32, i32, i32),
    /// La part du tampon qui vole : son image, bandes noires ôtées.
    pub clip: Box2,
    pub from: Affine,
    pub to: Affine,
    pub ms: f64,
}

impl FlightPlan {
    /// `picture` : l'image dans le tampon ; elle part de `from` et arrive sur `to` (écran).
    pub fn new(picture: &Box2, from: &Box2, to: &Box2, ms: f64) -> Self {
        let x = from.x.min(to.x).floor();
        let y = from.y.min(to.y).floor();
        let right = (from.x + from.width).max(to.x + to.width).ceil();
        let bottom = (from.y + from.height).max(to.y + to.height).ceil();
        let stage = (
            x as i32,
            y as i32,
            (right - x).max(1.0) as i32,
            (bottom - y).max(1.0) as i32,
        );
        Self {
            stage,
            clip: *picture,
            from: fit(picture, from, (x, y)),
            to: fit(picture, to, (x, y)),
            ms: ms.max(0.0),
        }
    }

    /// La transformation à l'avancement `t` (0 → 1), la courbe appliquée — ce que le compositeur
    /// montre à `t·ms` (bancs et essais : la référence des polynômes).
    pub fn at(&self, t: f64) -> Affine {
        let e = ease_out_cubic(t);
        let lerp = |a: f64, b: f64| a + (b - a) * e;
        Affine {
            sx: lerp(self.from.sx, self.to.sx),
            sy: lerp(self.from.sy, self.to.sy),
            dx: lerp(self.from.dx, self.to.dx),
            dy: lerp(self.from.dy, self.to.dy),
        }
    }
}

/// Les coefficients `[c0, c1, c2, c3]` du polynôme `v(τ) = c0 + c1·τ + c2·τ² + c3·τ³` (τ en
/// SECONDES) qui va de `a` à `b` en `ms` millisecondes selon l'ease-out cubique : avec `u = τ/T`,
/// `1 − (1 − u)³ = 3u − 3u² + u³`. C'est la forme qu'attend `IDCompositionAnimation::AddCubic`.
pub fn cubic(a: f64, b: f64, ms: f64) -> [f64; 4] {
    let t = ms / 1000.0;
    if t <= 0.0 {
        return [b, 0.0, 0.0, 0.0];
    }
    let delta = b - a;
    [a, 3.0 * delta / t, -3.0 * delta / (t * t), delta / (t * t * t)]
}

/// La valeur du polynôme `cubic` à `τ` secondes.
pub fn eval(c: &[f64; 4], tau: f64) -> f64 {
    c[0] + tau * (c[1] + tau * (c[2] + tau * c[3]))
}

#[cfg(test)]
#[path = "win_flight_tests.rs"]
mod tests;
