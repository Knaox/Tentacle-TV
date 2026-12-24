//! TENTACLE (retouche n° 1) — une couche « dessus » à la taille de ce qu'elle montre.
//!
//! La couche du contenu des verres avait la taille de la fenêtre : trois images de 20 Mo pour une
//! barre de 60 points (+66 Mo d'empreinte, mesuré au banc). Elle prend maintenant l'ENVELOPPE de
//! ses primitives (pixels entiers, bornée à la page) et ses primitives sont décalées d'autant. Une
//! scène qui porte un CHEMIN garde la page entière : les chemins passent par une texture
//! intermédiaire à la taille de la page.
use gpui::{Bounds, ContentMask, ScaledPixels, Scene, TransformationMatrix, point, size};

fn rect(x: f32, y: f32, w: f32, h: f32) -> Bounds<ScaledPixels> {
    Bounds::new(point(ScaledPixels(x), ScaledPixels(y)), size(ScaledPixels(w), ScaledPixels(h)))
}

/// La page entière, en pixels.
pub(crate) fn full(page: (f32, f32)) -> Bounds<ScaledPixels> {
    rect(0.0, 0.0, page.0, page.1)
}

/// L'enveloppe de ce que montre `scene`, en pixels entiers, bornée à la page ; `None` : rien.
pub(crate) fn frame_of(scene: &Scene, page: (f32, f32)) -> Option<Bounds<ScaledPixels>> {
    let full = full(page);
    if !scene.paths.is_empty() {
        return Some(full);
    }
    let mut hull: Option<Bounds<ScaledPixels>> = None;
    let mut add = |bounds: Bounds<ScaledPixels>, mask: &ContentMask<ScaledPixels>| {
        let seen = bounds.intersect(&mask.bounds);
        if !seen.is_empty() {
            hull = Some(hull.map_or(seen, |hull| hull.union(&seen)));
        }
    };
    for shadow in &scene.shadows {
        // Le flou d'une ombre déborde de sa boîte (trois rayons, comme le nuanceur).
        let margin = shadow.blur_radius.0 * 3.0;
        let b = shadow.bounds;
        add(
            rect(b.origin.x.0 - margin, b.origin.y.0 - margin, b.size.width.0 + 2.0 * margin, b.size.height.0 + 2.0 * margin),
            &shadow.content_mask,
        );
    }
    scene.quads.iter().for_each(|p| add(p.bounds, &p.content_mask));
    scene.underlines.iter().for_each(|p| add(p.bounds, &p.content_mask));
    scene.monochrome_sprites.iter().for_each(|p| add(p.bounds, &p.content_mask));
    scene.subpixel_sprites.iter().for_each(|p| add(p.bounds, &p.content_mask));
    scene.polychrome_sprites.iter().for_each(|p| add(p.bounds, &p.content_mask));
    scene.surfaces.iter().for_each(|p| add(p.bounds, &p.content_mask));
    let hull = hull?;
    let (x0, y0) = (hull.origin.x.0.floor().max(0.0), hull.origin.y.0.floor().max(0.0));
    let x1 = (hull.origin.x.0 + hull.size.width.0).ceil().min(page.0);
    let y1 = (hull.origin.y.0 + hull.size.height.0).ceil().min(page.1);
    (x1 > x0 && y1 > y0).then(|| rect(x0, y0, x1 - x0, y1 - y0))
}

/// La couche du contenu d'un VERRE : la boîte du verre au moins. Elle ne bouge donc pas quand son contenu change (un survol,
/// une ligne de plus) : une couche qui change de cadre peut se voir une trame sans son image.
pub(crate) fn frame_in(scene: &Scene, page: (f32, f32), glass: &Bounds<ScaledPixels>) -> Option<Bounds<ScaledPixels>> {
    let hull = frame_of(scene, page)?;
    let seen = glass.intersect(&full(page));
    if seen.is_empty() {
        return Some(hull);
    }
    let whole = hull.union(&seen);
    let (x0, y0) = (whole.origin.x.0.floor(), whole.origin.y.0.floor());
    let (x1, y1) = ((whole.origin.x.0 + whole.size.width.0).ceil(), (whole.origin.y.0 + whole.size.height.0).ceil());
    Some(rect(x0, y0, x1.min(page.0) - x0, y1.min(page.1) - y0))
}

fn shift_bounds(bounds: &mut Bounds<ScaledPixels>, dx: f32, dy: f32) {
    bounds.origin.x.0 -= dx;
    bounds.origin.y.0 -= dy;
}

/// Une transformation appliquée en coordonnées de la page : `T'(p − o) = T(p) − o`.
fn shift_transform(transform: &mut TransformationMatrix, dx: f32, dy: f32) {
    let r = transform.rotation_scale;
    transform.translation[0] += r[0][0] * dx + r[0][1] * dy - dx;
    transform.translation[1] += r[1][0] * dx + r[1][1] * dy - dy;
}

/// Décale toute la scène de `(dx, dy)` pixels (l'origine de sa couche). Sans chemin (voir `frame_of`).
pub(crate) fn shift(scene: &mut Scene, dx: f32, dy: f32) {
    if dx == 0.0 && dy == 0.0 {
        return;
    }
    for p in &mut scene.shadows {
        shift_bounds(&mut p.bounds, dx, dy);
        shift_bounds(&mut p.content_mask.bounds, dx, dy);
        shift_bounds(&mut p.element_bounds, dx, dy);
    }
    macro_rules! plain {
        ($field:ident) => {
            for p in &mut scene.$field {
                shift_bounds(&mut p.bounds, dx, dy);
                shift_bounds(&mut p.content_mask.bounds, dx, dy);
            }
        };
    }
    plain!(quads);
    plain!(underlines);
    plain!(polychrome_sprites);
    plain!(surfaces);
    for p in &mut scene.monochrome_sprites {
        shift_bounds(&mut p.bounds, dx, dy);
        shift_bounds(&mut p.content_mask.bounds, dx, dy);
        shift_transform(&mut p.transformation, dx, dy);
    }
    for p in &mut scene.subpixel_sprites {
        shift_bounds(&mut p.bounds, dx, dy);
        shift_bounds(&mut p.content_mask.bounds, dx, dy);
        shift_transform(&mut p.transformation, dx, dy);
    }
}
