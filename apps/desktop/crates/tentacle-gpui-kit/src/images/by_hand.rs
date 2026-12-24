//! Une image peinte À LA MAIN (`Window::paint_image`), hors d'une boîte : un grand mouvement, l'attente d'un film.
use std::sync::Arc;

use gpui::{App, Pixels, RenderImage, Size, Window};

use super::{fit, pipeline};

/// L'image elle-même, décodée pour cette taille d'affichage, si elle est prête (demandée sinon, et tenue en service) :
/// pour un grand mouvement qui la peint lui-même (`Window::paint_image`), à une place qui change à chaque image.
pub fn picture(url: &str, display: Size<Pixels>, window: &mut Window, cx: &mut App) -> Option<Arc<RenderImage>> {
    let uri = fit::cache_uri(url, display, window.scale_factor(), false, None, None);
    let pipeline = pipeline(cx);
    pipeline
        .update(cx, |pipeline, cx| pipeline.fetch_in_view(uri, true, window, cx))
        .and_then(Result::ok)
}

/// L'image ENTIÈRE de cette adresse, celle qu'une fiche demande : prête, sinon demandée, et tenue en service.
pub fn whole_picture(url: &str, window: &mut Window, cx: &mut App) -> Option<Arc<RenderImage>> {
    let pipeline = pipeline(cx);
    pipeline
        .update(cx, |pipeline, cx| {
            pipeline.fetch_in_view(url.to_owned(), true, window, cx)
        })
        .and_then(Result::ok)
}
