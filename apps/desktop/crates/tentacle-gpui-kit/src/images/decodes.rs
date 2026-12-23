//! LES DÉCODAGES menés en même temps, selon la taille de l'image. Un décodage tient l'image ENTIÈRE (un fond
//! 4K : ~33 Mo, plus ses copies de conversion, de réduction et de flou) : sans borne, l'accueil en lançait
//! des dizaines à la fois — pics de +2 Go de mémoire privée mesurés sous Windows (18/11). Deux GRANDES à la
//! fois, donc. Une affiche, elle, en tient un ou deux : comptée comme un fond, une page de vingt affiches se
//! décodait deux par deux, les autres cœurs au repos — les petites ont leurs places à elles.
use std::sync::LazyLock;

use smol::lock::{Semaphore, SemaphoreGuard};

/// Au-delà (en pixels de la source), une image est GRANDE : une affiche de 450 de haut en a 0,14 million, un
/// fond de 1 920 en a deux.
const SMALL: u64 = 1_000_000;

/// 2, ou `TENTACLE_IMAGE_DECODES` (banc de mesure).
static LARGE_PLACES: LazyLock<Semaphore> = LazyLock::new(|| {
    let limit = std::env::var("TENTACLE_IMAGE_DECODES")
        .ok()
        .and_then(|value| value.parse().ok());
    Semaphore::new(limit.unwrap_or(2).max(1))
});
/// La moitié des cœurs, entre 2 et 5 : l'interface garde les siens.
static SMALL_PLACES: LazyLock<Semaphore> = LazyLock::new(|| {
    let cores = std::thread::available_parallelism().map_or(4, usize::from);
    Semaphore::new((cores / 2).clamp(2, 5))
});
/// À l'approche seulement (pas encore à l'écran) : une grande, deux petites ; le reste est à ce qu'on voit.
static NEAR_LARGE: Semaphore = Semaphore::new(1);
static NEAR_SMALL: Semaphore = Semaphore::new(2);

/// Une place de décodage ; rendue en tombant.
pub(super) struct Place {
    _near: Option<SemaphoreGuard<'static>>,
    _decoding: SemaphoreGuard<'static>,
}

/// La taille lue dans l'en-tête, sans décoder ; illisible (un SVG), l'image compte comme grande.
fn is_small(bytes: &[u8]) -> bool {
    let reader = image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format();
    let size = reader.ok().and_then(|reader| reader.into_dimensions().ok());
    size.is_some_and(|(width, height)| u64::from(width) * u64::from(height) <= SMALL)
}

pub(super) async fn place(bytes: &[u8], near: bool) -> Place {
    let (places, few): (&'static Semaphore, _) = if is_small(bytes) {
        (&SMALL_PLACES, &NEAR_SMALL)
    } else {
        (&LARGE_PLACES, &NEAR_LARGE)
    };
    let near = if near { Some(few.acquire().await) } else { None };
    Place {
        _near: near,
        _decoding: places.acquire().await,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(width: u32, height: u32) -> Vec<u8> {
        let mut out = std::io::Cursor::new(Vec::new());
        let blank = image::RgbaImage::new(width, height);
        blank.write_to(&mut out, image::ImageFormat::Png).expect("un PNG");
        out.into_inner()
    }

    #[test]
    fn a_poster_is_small_and_a_backdrop_is_not() {
        assert!(is_small(&png(300, 450)));
        assert!(!is_small(&png(1920, 1080)));
        assert!(!is_small(b"<svg/>"), "sans taille connue : grande, par prudence");
    }
}
