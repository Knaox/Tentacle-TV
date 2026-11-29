//! TENTACLE (retouche n° 1) — une couche « dessus » inchangée ne se redessine pas.
//!
//! Une page qui défile sous la barre redessine la page à chaque image, pas le contenu du verre :
//! sa couche garde l'image présentée (une `CAMetalLayer` montre sa dernière image) — ni rendu, ni
//! composition de plus. Deux scènes sont « les mêmes » si chaque primitive a les mêmes octets, son
//! ORDRE de dessin excepté (il bouge avec ce qui défile dessous ; l'ordre relatif de deux primitives
//! qui se recouvrent, lui, ne change pas). Les structures sont `repr(C)` sans octet de bourrage —
//! GPUI les relit déjà en octets pour ses tampons d'instances. Un chemin ou une surface vidéo : on
//! redessine toujours.
use std::mem::size_of;
use std::slice;

use gpui::Scene;

/// Les octets d'une primitive, sans son ordre (le premier champ, un `u32`, de chacune).
fn without_order<T: Copy>(item: &T) -> &[u8] {
    // SAFETY : `T` est une primitive `repr(C)` de GPUI, sans bourrage (relue en octets par
    // `write_instances`) ; la tranche couvre exactement l'objet emprunté.
    let bytes = unsafe { slice::from_raw_parts((item as *const T).cast::<u8>(), size_of::<T>()) };
    &bytes[size_of::<u32>()..]
}

fn same_list<T: Copy>(a: &[T], b: &[T]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| without_order(x) == without_order(y))
}

/// `a` et `b` donnent la même image.
pub(crate) fn same(a: &Scene, b: &Scene) -> bool {
    a.paths.is_empty()
        && b.paths.is_empty()
        && a.surfaces.is_empty()
        && b.surfaces.is_empty()
        && same_list(&a.shadows, &b.shadows)
        && same_list(&a.quads, &b.quads)
        && same_list(&a.underlines, &b.underlines)
        && same_list(&a.monochrome_sprites, &b.monochrome_sprites)
        && same_list(&a.subpixel_sprites, &b.subpixel_sprites)
        && same_list(&a.polychrome_sprites, &b.polychrome_sprites)
}
