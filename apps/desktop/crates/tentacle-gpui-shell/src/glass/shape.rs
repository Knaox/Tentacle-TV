//! La FORME d'un verre rogné. PURE, testée.
use gpui::{Bounds, ScaledPixels};

/// La forme du verre : sa boîte, sauf quand sa découpe est plus PETITE dans les deux sens — la boîte
/// d'une ouverture (`components/opening.rs` : le menu grandit depuis son coin d'ancrage, rogné) ; le
/// verre prend alors la forme de la boîte, coins arrondis, comme le verre MIS À L'ÉCHELLE de la
/// référence (`floatingMotion.ts`). Rognée d'un seul côté (défilement, bord de la fenêtre) : la
/// boîte, coupée net. PUR, testé.
pub(super) fn shaped(bounds: &Bounds<ScaledPixels>, clip: &Bounds<ScaledPixels>) -> Bounds<ScaledPixels> {
    let inside = bounds.intersect(clip);
    let narrower = inside.size.width.0 < bounds.size.width.0 - 0.5;
    let shorter = inside.size.height.0 < bounds.size.height.0 - 0.5;
    if narrower && shorter && !inside.is_empty() {
        inside
    } else {
        *bounds
    }
}
