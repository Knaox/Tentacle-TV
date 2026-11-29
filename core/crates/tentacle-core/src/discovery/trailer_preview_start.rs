//! Le DÉPART d'un aperçu : le niveau du flux HLS par lequel la mini-carte commence — le plus petit
//! qui couvre ENTIÈREMENT son cadre vidéo en pixels de l'écran (`previewLevelCap.ts` du web :
//! 720p sur un écran Retina, 360p en densité 1), jamais un niveau agrandi. C'est celui que le
//! serveur a LU D'AVANCE (`warmStart` : la variante la plus riche jusqu'à 720p et la plus petite
//! d'au moins 360p, leur premier segment) : le lecteur le prend par le maître à hauteur fixe
//! (`master-<h>.m3u8`, une seule variante et son audio). Le maître entier ferait ouvrir à mpv
//! TOUTES les variantes — la 1080p comprise, jamais préparée — avant la première image (D-5).

use super::trailer_stream::RelayStream;

/// Le cadre supposé quand il n'est pas connu : la plus grande mini-carte (`FALLBACK_BOX`).
pub const FALLBACK_FRAME: (f64, f64) = (560.0, 315.0);

/// La hauteur du niveau de départ pour un cadre `width` × `height` (points) à l'échelle `scale` ;
/// `None` sans niveau connu (MP4, bande-annonce locale) : pas de plafond.
pub fn start_height(heights: &[f64], width: f64, height: f64, scale: f64) -> Option<f64> {
    let levels: Vec<f64> = heights.iter().copied().filter(|h| h.is_finite() && *h > 0.0).collect();
    if levels.is_empty() {
        return None;
    }
    let (width, height) = if width > 0.0 && height > 0.0 {
        (width, height)
    } else {
        FALLBACK_FRAME
    };
    let scale = if scale > 0.0 { scale } else { 1.0 };
    let (need_w, need_h) = (width * scale, height * scale);
    // Les niveaux d'une bande-annonce sont en 16:9 : sa largeur suit sa hauteur.
    let covers = |h: f64| (h * 16.0 / 9.0).round() >= need_w.floor() && h >= need_h.floor();
    let covering = levels.iter().copied().filter(|h| covers(*h)).reduce(f64::min);
    covering.or_else(|| levels.iter().copied().reduce(f64::max))
}

/// Le flux à donner au lecteur : le maître à hauteur fixe d'un flux HLS relayé, sinon le même.
pub fn start_stream(stream: &RelayStream, heights: &[f64], width: f64, height: f64, scale: f64) -> RelayStream {
    let Some(level) = start_height(heights, width, height, scale).filter(|_| stream.hls) else {
        return stream.clone();
    };
    // Un maître donné DANS l'adresse (connexion directe) : réduit ici même, à ce niveau.
    if let Some(text) = super::trailer_master_render::inline_text(&stream.url) {
        return RelayStream {
            url: super::trailer_master_render::inline_url(&super::trailer_master_render::at_height(text, level)),
            hls: true,
        };
    }
    let (path, query) = match stream.url.split_once('?') {
        Some((path, query)) => (path, Some(query)),
        None => (stream.url.as_str(), None),
    };
    let Some(base) = path
        .strip_suffix("/master.m3u8")
        .filter(|base| base.contains("/api/trailers/hls/"))
    else {
        return stream.clone();
    };
    let mut url = format!("{base}/master-{}.m3u8", level as u32);
    if let Some(query) = query {
        url.push('?');
        url.push_str(query);
    }
    RelayStream { url, hls: true }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hls(url: &str) -> RelayStream {
        RelayStream {
            url: url.to_owned(),
            hls: true,
        }
    }

    #[test]
    fn retina_starts_at_720_density_one_at_360() {
        let ladder = [1080.0, 720.0, 360.0, 144.0];
        assert_eq!(start_height(&ladder, 415.0, 233.0, 2.0), Some(720.0));
        assert_eq!(start_height(&ladder, 560.0, 315.0, 2.0), Some(720.0));
        assert_eq!(start_height(&ladder, 415.0, 233.0, 1.0), Some(360.0));
        // Un cadre pas encore posé : la plus grande mini-carte.
        assert_eq!(start_height(&ladder, 0.0, 0.0, 2.0), Some(720.0));
    }

    #[test]
    fn never_an_enlarged_level_but_the_largest_when_none_covers() {
        // 480p couvre 830 × 467 (854 × 480) : la 1080p n'est pas prise.
        assert_eq!(start_height(&[1080.0, 480.0, 360.0], 415.0, 233.0, 2.0), Some(480.0));
        assert_eq!(start_height(&[480.0, 360.0], 560.0, 315.0, 2.0), Some(480.0));
        assert_eq!(start_height(&[], 415.0, 233.0, 2.0), None);
    }

    #[test]
    fn the_relayed_master_becomes_the_fixed_height_master() {
        let master = hls("https://srv.test/api/trailers/hls/dQw4w9WgXcQ/master.m3u8?t=abc");
        let start = start_stream(&master, &[1080.0, 720.0, 360.0], 415.0, 233.0, 2.0);
        assert_eq!(
            start.url,
            "https://srv.test/api/trailers/hls/dQw4w9WgXcQ/master-720.m3u8?t=abc"
        );
        // Sans niveaux, un MP4, une adresse qui n'est pas celle du relais : inchangé.
        assert_eq!(start_stream(&master, &[], 415.0, 233.0, 2.0), master);
        let mp4 = RelayStream {
            url: "https://srv.test/api/trailers/file/x.mp4".to_owned(),
            hls: false,
        };
        assert_eq!(start_stream(&mp4, &[720.0], 415.0, 233.0, 2.0), mp4);
        let foreign = hls("https://cdn.test/master.m3u8");
        assert_eq!(start_stream(&foreign, &[720.0], 415.0, 233.0, 2.0), foreign);
    }
}
