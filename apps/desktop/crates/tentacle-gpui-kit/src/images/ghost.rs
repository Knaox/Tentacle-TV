//! LE FANTÔME D'UNE IMAGE — la carte graphique l'a, sa copie en mémoire vive se rend.
//!
//! GPUI garde chaque image deux fois : ses pixels (pour l'envoyer à l'atlas) et la tuile de l'atlas. `paint_image` ne
//! relit les pixels qu'au PREMIER envoi ; ensuite seuls comptent l'identifiant et les dimensions. Une image peinte se
//! remplace donc par un « fantôme » : même identifiant, mêmes dimensions, tampon de zéros jamais touché (des pages
//! `mmap` neuves : aucune mémoire physique). ⚠️ Qui en fait un tient aussi la tuile : elle ne quitte l'atlas que par
//! `App::drop_image`, avec lui — les pixels ne lui sont jamais redemandés.
use std::sync::Arc;

use gpui::{App, RenderImage};
use image::Frame;
use smallvec::SmallVec;

/// Au-delà, un tampon de pixels va droit au système (`big_alloc::BIG`, le même seuil) : des zéros n'y coûtent rien. En
/// dessous, ils coûteraient autant que l'image.
pub(super) const BIG_BUFFER: usize = if cfg!(target_os = "linux") {
    64 * 1024
} else {
    256 * 1024
};

/// Le fantôme de `image` ; `None` : trop petite pour y gagner, animée, ou témoin d'une mesure
/// (`TENTACLE_IMAGE_GHOST=off`).
pub(super) fn of(image: &RenderImage) -> Option<Arc<RenderImage>> {
    let size = image.size(0);
    let (width, height) = (size.width.0.max(0) as u32, size.height.0.max(0) as u32);
    let bytes = width as usize * height as usize * 4;
    if bytes < BIG_BUFFER || image.frame_count() != 1 || !enabled() {
        return None;
    }
    let buffer = image::RgbaImage::from_raw(width, height, vec![0_u8; bytes])?;
    let frames: SmallVec<[Frame; 1]> = SmallVec::from_buf([Frame::new(buffer)]);
    let mut ghost = RenderImage::new(frames);
    ghost.id = image.id;
    Some(Arc::new(ghost))
}

/// Pour qui tient une image hors du cache du kit : elle vient d'être peinte (`paint_image` a réussi), sa copie en
/// mémoire vive se rend. À rappeler sans crainte : un fantôme ne se refait pas (`false`).
pub fn painted(held: &mut Arc<RenderImage>, done: &mut bool, cx: &App) {
    if std::mem::replace(done, true) {
        return;
    }
    if let Some(ghost) = of(held) {
        let_go(vec![std::mem::replace(held, ghost)], cx);
    }
}

/// Lâche ces images à côté du fil de l'interface : rendre leurs pages au système prend de l'ordre d'une
/// milliseconde pour un fond d'écran entier.
pub(super) fn let_go(images: Vec<Arc<RenderImage>>, cx: &App) {
    if !images.is_empty() {
        cx.background_executor().spawn(async move { drop(images) }).detach();
    }
}

/// Sans le gros allocateur (`TENTACLE_IMAGE_GHOST=off`), un tampon de zéros ne serait pas gratuit.
fn enabled() -> bool {
    use std::sync::OnceLock;
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var("TENTACLE_IMAGE_GHOST").as_deref() != Ok("off"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::images::render_image_from_bgra;

    #[test]
    fn a_ghost_keeps_the_name_and_the_size_and_none_of_the_pixels() {
        let image = render_image_from_bgra(600, 300, vec![9; 600 * 300 * 4]).expect("une image");
        let ghost = of(&image).expect("assez grande");
        assert_eq!((ghost.id, ghost.size(0)), (image.id, image.size(0)));
        assert!(
            ghost
                .as_bytes(0)
                .is_some_and(|bytes| bytes.iter().all(|byte| *byte == 0))
        );
        let small = render_image_from_bgra(64, 64, vec![9; 64 * 64 * 4]).expect("une image");
        assert!(of(&small).is_none(), "des zéros y coûteraient autant");
    }
}
