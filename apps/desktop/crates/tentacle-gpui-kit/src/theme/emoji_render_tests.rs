//! Les emoji DESSINÉS par le vrai système de texte de GPUI sous Linux (cosmic-text + swash), sans
//! écran : une ligne en Figtree avec le repli de la racine (`fallbacks()`) doit donner, pour chaque
//! emoji, un glyphe en couleur aux dimensions non nulles.
//!
//! C'est l'essai qui manquait au M-6 : la police embarquée était bien enregistrée, mais GPUI
//! écarte toute police sans glyphe pour « m » (`load_family`), le repli restait VIDE et cosmic-text
//! retombait sur la Noto Color Emoji du système — en COLR v1 sous Fedora 43, donc 0 × 0 pixel.
use std::borrow::Cow;

use gpui::{Font, FontRun, FontStyle, FontWeight, RenderGlyphParams, point, px};

use super::EMOJI_FONT;

const FIGTREE: &[u8] = include_bytes!("../../assets/fonts/Figtree-W400.ttf");

/// Les emoji du chat de Watch Together les plus envoyés, et une séquence à ZWJ.
const SAMPLES: &[&str] = &["😀", "❤️", "🎉", "👍", "🐙", "😂", "🔥", "👍🏽", "🧑‍🚀"];

#[test]
fn chaque_emoji_du_chat_se_dessine_en_couleur_avec_le_repli_de_la_racine() {
    let text_system = gpui_platform::current_platform(true).text_system();
    text_system
        .add_fonts(vec![Cow::Borrowed(FIGTREE), Cow::Borrowed(EMOJI_FONT)])
        .expect("polices embarquées");
    let font = Font {
        family: super::super::FONT_TEXT.into(),
        features: Default::default(),
        fallbacks: super::fallbacks(),
        weight: FontWeight::NORMAL,
        style: FontStyle::Normal,
    };
    let font_id = text_system.font_id(&font).expect("Figtree");
    for sample in SAMPLES {
        let text = format!("a{sample}");
        let layout = text_system.layout_line(
            &text,
            px(16.),
            &[FontRun {
                len: text.len(),
                font_id,
            }],
        );
        let emoji = layout
            .runs
            .iter()
            .flat_map(|run| run.glyphs.iter().map(move |glyph| (run.font_id, glyph)))
            .find(|(_, glyph)| glyph.index >= 1)
            .unwrap_or_else(|| panic!("{sample} : aucun glyphe"));
        assert_ne!(emoji.0, font_id, "{sample} : rendu par Figtree, pas par le repli");
        assert!(emoji.1.is_emoji, "{sample} : glyphe pas en couleur");
        let bounds = text_system
            .glyph_raster_bounds(&RenderGlyphParams {
                font_id: emoji.0,
                glyph_id: emoji.1.id,
                font_size: px(16.),
                subpixel_variant: point(0, 0),
                scale_factor: 2.,
                is_emoji: true,
                subpixel_rendering: false,
                dilation: 0,
            })
            .expect("bornes du glyphe");
        assert!(
            bounds.size.width.0 > 0 && bounds.size.height.0 > 0,
            "{sample} : 0 pixel ({:?}) — la police choisie n'est pas la CBDT embarquée",
            bounds.size
        );
    }
}
