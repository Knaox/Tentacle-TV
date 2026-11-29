//! LA VIGNETTE d'une ligne, lue sur le disque — `ui/RowThumb.tsx` : `meta/<id>/backdrop.jpg` puis
//! `primary.jpg` pour un film (l'affiche 2:3 se rognerait mal), l'inverse pour un épisode ; le premier
//! qui se lit. Les à-côtés d'un transfert arrivent APRÈS le média : tant qu'aucun n'est là, le repère.
//!
//! Le chargeur d'images du kit ne lit pas les fichiers : l'image est décodée ici, hors du fil de
//! l'interface, réduite à la taille de la vignette (× 2, l'écran Retina), puis confiée au kit
//! (`images::render_image_from_bgra`). Gardée pour la séance ; une absence se redemande plus tard.
//! Besoin déposé au socle : que `ImageBox` lise un fichier local (le fondu et le cache du kit).
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{Context, RenderImage};
use tentacle_gpui_kit::images;

use super::downloads::DownloadsPage;
use crate::driver;

/// La vignette, en pixels (92 × 52 points, à l'échelle 2).
const SIZE: (u32, u32) = (184, 104);
/// Une image absente se recherche au plus toutes ces secondes (elle peut arriver avec les à-côtés).
const RETRY: Duration = Duration::from_secs(5);

enum Thumb {
    Loading,
    Ready(Arc<RenderImage>),
    Missing(Instant),
}

thread_local! {
    static THUMBS: RefCell<HashMap<String, Thumb>> = RefCell::new(HashMap::new());
}

fn candidates(item_id: &str, episode: bool) -> Vec<PathBuf> {
    let Some(root) = driver::disk::media_root() else {
        return Vec::new();
    };
    let names = if episode {
        ["primary.jpg", "backdrop.jpg"]
    } else {
        ["backdrop.jpg", "primary.jpg"]
    };
    names
        .iter()
        .map(|name| root.join("meta").join(item_id).join(name))
        .collect()
}

/// Décode le premier fichier lisible, recadré « cover » à la taille de la vignette, en BGRA.
fn decode(paths: &[PathBuf]) -> Option<(u32, u32, Vec<u8>)> {
    for path in paths {
        let Ok(image) = image::open(path) else {
            continue;
        };
        let mut rgba = image
            .resize_to_fill(SIZE.0, SIZE.1, image::imageops::FilterType::Triangle)
            .to_rgba8();
        for pixel in rgba.pixels_mut() {
            pixel.0.swap(0, 2);
        }
        let (width, height) = rgba.dimensions();
        return Some((width, height, rgba.into_raw()));
    }
    None
}

/// La vignette de ce titre si elle est prête ; sinon sa lecture part (une fois), et la fenêtre se
/// redessine à son arrivée.
pub fn thumb(item_id: &str, episode: bool, cx: &mut Context<DownloadsPage>) -> Option<Arc<RenderImage>> {
    let wanted = THUMBS.with(|thumbs| match thumbs.borrow().get(item_id) {
        Some(Thumb::Ready(image)) => Err(Some(image.clone())),
        Some(Thumb::Loading) => Err(None),
        Some(Thumb::Missing(at)) if at.elapsed() < RETRY => Err(None),
        _ => Ok(()),
    });
    if let Err(known) = wanted {
        return known;
    }
    THUMBS.with(|thumbs| thumbs.borrow_mut().insert(item_id.to_owned(), Thumb::Loading));
    let paths = candidates(item_id, episode);
    let key = item_id.to_owned();
    let decoding = cx.background_executor().spawn(async move { decode(&paths) });
    cx.spawn(async move |page, cx| {
        let decoded = decoding.await;
        let thumb = decoded
            .and_then(|(width, height, bgra)| images::render_image_from_bgra(width, height, bgra))
            .map_or(Thumb::Missing(Instant::now()), Thumb::Ready);
        THUMBS.with(|thumbs| thumbs.borrow_mut().insert(key, thumb));
        page.update(cx, |_, cx| cx.notify()).ok();
    })
    .detach();
    None
}
