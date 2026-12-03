//! La largeur de vidéo que l'utilisateur a CHOISIE pour le PiP — molette, bord tiré —, reprise au
//! PiP suivant et d'un lancement à l'autre : un réglage de L'APPAREIL, à la clé de la référence
//! (`pipGeometry.ts`, `rememberedPipWidth` / `rememberPipWidth` : celle qu'Electron a laissée, que
//! la reprise de son profil apporte). Écrite au GESTE seulement — jamais d'après une image de
//! l'animation, qui passe par la taille du lecteur.
//!
//! ⚠️ La clé traverse : même nom, même format (`String(Math.round(width))`) — jamais renommée.
use gpui::App;
use tentacle_gpui_kit::device;

use super::rules::MIN_VIDEO_WIDTH;

const WIDTH_KEY: &str = "tentacle_pip_video_width";
/// L'ancienne clé de la référence (elle retenait aussi la taille du LECTEUR) : jamais lue,
/// effacée à la première largeur choisie, comme le fait `rememberPipWidth`.
const LEGACY_WIDTH_KEY: &str = "tentacle_pip_width";

/// Lue comme la référence : un nombre fini, au moins la largeur minimale ; sinon rien.
fn parse(raw: Option<&str>) -> Option<f64> {
    raw.and_then(|text| text.trim().parse::<f64>().ok())
        .filter(|width| width.is_finite() && *width >= MIN_VIDEO_WIDTH)
}

/// `String(Math.round(width))` ; une largeur illisible ou sous le minimum ne s'écrit pas.
fn stored(width: f64) -> Option<String> {
    (width.is_finite() && width >= MIN_VIDEO_WIDTH).then(|| ((width + 0.5).floor() as i64).to_string())
}

/// La largeur retenue ; `None` : jamais choisie (la taille de départ s'applique).
pub fn width(cx: &App) -> Option<f64> {
    parse(device::get(WIDTH_KEY, cx).as_deref())
}

/// Retient la largeur choisie (le stockage n'écrit rien quand la valeur ne change pas).
pub fn set_width(width: f64, cx: &App) {
    if let Some(text) = stored(width) {
        device::set(WIDTH_KEY, &text, cx);
        device::remove(LEGACY_WIDTH_KEY, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stored_width_reads_like_the_reference() {
        assert_eq!(parse(Some("640")), Some(640.0));
        assert_eq!(parse(Some("512.4")), Some(512.4));
        assert_eq!(parse(Some("256")), Some(256.0));
        // Jamais choisie, illisible, sous le minimum : rien.
        assert_eq!(parse(None), None);
        assert_eq!(parse(Some("grand")), None);
        assert_eq!(parse(Some("NaN")), None);
        assert_eq!(parse(Some("inf")), None);
        assert_eq!(parse(Some("120")), None);
    }

    #[test]
    fn the_width_is_written_as_a_whole_number() {
        assert_eq!(stored(640.4).as_deref(), Some("640"));
        assert_eq!(stored(640.5).as_deref(), Some("641"));
        assert_eq!(stored(100.0), None);
        assert_eq!(stored(f64::NAN), None);
        assert_eq!(stored(f64::INFINITY), None);
    }
}
