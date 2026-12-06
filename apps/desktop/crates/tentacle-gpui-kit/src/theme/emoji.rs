//! Les EMOJI en couleur sous Linux (M-6, vague 4M).
//!
//! GPUI dessine le texte sous Linux par cosmic-text + swash, qui ne rendent que les emoji en bitmap
//! (CBDT) ou en COLR v0. Fedora 43 — donc Bazzite — livre Noto Color Emoji en COLR v1 : swash n'en
//! tire aucun pixel, les emoji étaient INVISIBLES (même panne que Zed, zed-industries/zed#42255).
//! L'app ne dépend donc d'aucune police d'emoji du système : elle embarque la Noto Color Emoji en
//! CBDT sous une famille à elle (`apps/desktop/tools/emoji_font.py` : provenance, empreinte,
//! renommage), posée en REPLI de tout le texte de la fenêtre (`with_fallback`, à la racine) — un
//! caractère que Figtree ou Bricolage n'ont pas part vers elle avant tout repli du système.
//! Elle porte un « m » muet (`emoji_font.py`) : GPUI écarte toute police sans « m », et sans lui ce
//! repli restait vide — les emoji retombaient sur la COLR v1 du système, invisibles (06/12, demande
//! « je vois pas les emojis dans le chat » ; `emoji_render_tests.rs` le tient).
//!
//! macOS (Core Text, Apple Color Emoji) et Windows (DirectWrite, Segoe UI Emoji) savent déjà : rien
//! n'y est embarqué ni posé. ~10,7 Mo dans l'exécutable Linux, jamais copiés en mémoire
//! (`Cow::Borrowed`) : seules les pages des emoji dessinés sont lues.
use gpui::Styled;

/// La famille de la police embarquée (table `name` réécrite par `emoji_font.py`).
pub const EMOJI_FAMILY: &str = "Tentacle Color Emoji";

/// La police, enregistrée par `fonts::install` (Linux seulement).
#[cfg(target_os = "linux")]
pub(super) const EMOJI_FONT: &[u8] = include_bytes!("../../assets/fonts/emoji/TentacleColorEmoji.ttf");

/// Le repli d'emoji d'une police fabriquée à la main (`Font { .., fallbacks }`, une ligne mise en forme
/// hors des styles) ; `None` hors de Linux.
pub fn fallbacks() -> Option<gpui::FontFallbacks> {
    cfg!(target_os = "linux").then(|| gpui::FontFallbacks::from_fonts(vec![EMOJI_FAMILY.to_string()]))
}

/// Pose le repli d'emoji sur un élément RACINE : tout le texte dessous en hérite (un `font_family`
/// d'un enfant ne change que la famille, pas le repli). Sans effet hors de Linux.
pub fn with_fallback<E: Styled>(element: E) -> E {
    #[cfg(target_os = "linux")]
    {
        let mut element = element;
        element.text_style().font_fallbacks = fallbacks();
        element
    }
    #[cfg(not(target_os = "linux"))]
    {
        element
    }
}

#[cfg(all(test, target_os = "linux"))]
#[path = "emoji_render_tests.rs"]
mod render_tests;

#[cfg(test)]
mod tests {
    /// La police embarquée porte la famille demandée et garde le nom PostScript que GPUI reconnaît
    /// pour la dessiner en couleur ; ses glyphes sont en bitmap couleur (CBDT), jamais en COLR v1.
    #[test]
    fn la_police_embarquee_est_la_cbdt_renommee() {
        let bytes = include_bytes!("../../assets/fonts/emoji/TentacleColorEmoji.ttf");
        let tags: Vec<&[u8]> = (0..u16::from_be_bytes([bytes[4], bytes[5]]) as usize)
            .map(|i| &bytes[12 + 16 * i..16 + 16 * i])
            .collect();
        assert!(tags.contains(&b"CBDT".as_slice()) && tags.contains(&b"CBLC".as_slice()));
        assert!(!tags.contains(&b"COLR".as_slice()));
        let utf16 = |s: &str| s.encode_utf16().flat_map(u16::to_be_bytes).collect::<Vec<u8>>();
        let has = |needle: &[u8]| bytes.windows(needle.len()).any(|w| w == needle);
        assert!(has(&utf16(super::EMOJI_FAMILY)), "famille renommée");
        assert!(has(&utf16("NotoColorEmoji")), "nom PostScript gardé");
    }
}
