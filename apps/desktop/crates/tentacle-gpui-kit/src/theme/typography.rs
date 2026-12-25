//! Typographie : les polices du web et l'échelle des tailles.
//!
//! Le web : Figtree pour le TEXTE (`--font-text`, `font-sans`), Bricolage
//! Grotesque pour les TITRES (`--font-display`, `h1`, `h2`, `text-display-*`),
//! toutes deux en police VARIABLE (`theme/fonts.css`). GPUI 0.2.2 (Core Text)
//! n'applique pas l'axe `wght` d'une police variable : on embarque des
//! INSTANCES statiques, aux graisses que le web emploie vraiment (400, 500,
//! 600, 650, 700, 800 ; titres jusqu'à 740 et 780), tirées des mêmes fichiers
//! (`tools/font_instances.py`). Sous-ensemble latin seul (comme le web pour
//! un texte français) ; un autre script retombe sur la police du système.
//!
//! Les titres de la « Mue » : `titles.rs`. GPUI n'a pas d'interlettrage — la maquette n'en
//! emploie pas ; ceux du web (`tracking_em`) ne sont pas rendus.

use gpui::{FontWeight, Pixels, Rems, Styled, px};

/// La famille du TEXTE (`--font-text`).
pub const FONT_TEXT: &str = "Figtree";
/// La famille des TITRES (`--font-display`).
pub const FONT_DISPLAY: &str = "Bricolage Grotesque";
/// La famille des TITRES de la « Mue » : la Bricolage en largeur 75, la condensée des affiches de
/// cinéma (graisses 700 et 800 ; 300 pour les mentions d'un générique, `WEIGHT_LIGHT`), dessinée pour les
/// GRANDS corps. Le NOM de l'app et les chiffres d'un pavé restent en `FONT_DISPLAY`.
///
/// Un navigateur règle l'axe optique de la police sur la taille du texte ; GPUI ne sait pas : un même
/// titre sortait 15 % trop étroit à 27 points. D'où deux autres dessins, et `title_family` qui choisit.
pub const FONT_TITLE: &str = TITLE_FAMILIES[0][HERE];
const FONT_TITLE_MID: &str = TITLE_FAMILIES[1][HERE];
const FONT_TITLE_TEXT: &str = TITLE_FAMILIES[2][HERE];

/// Leurs trois dessins, et le nom de chacun sous Windows, qui lit « Condensed » dans un nom de famille comme une LARGEUR
/// et range la police sous « Bricolage » (`fonts.rs`).
pub(super) const TITLE_FAMILIES: [[&str; 2]; 3] = [
    ["Bricolage Condensed", "Bricolage Kondensed"],
    ["Bricolage Condensed Mid", "Bricolage Kondensed Mid"],
    ["Bricolage Condensed Text", "Bricolage Kondensed Text"],
];
const HERE: usize = cfg!(windows) as usize;

/// La famille d'un titre à cette taille. `.text_scale(…)` et `components::title` la prennent d'eux-mêmes ; à
/// employer pour un texte composé à la main.
pub fn title_family(size: Pixels) -> &'static str {
    match f32::from(size) {
        size if size < 38.0 => FONT_TITLE_TEXT,
        size if size < 70.0 => FONT_TITLE_MID,
        _ => FONT_TITLE,
    }
}

/// Ancien nom du socle : la famille par défaut de l'application.
pub const FONT_FAMILY: &str = FONT_TEXT;
/// La famille à chasse fixe (`font-mono` de Tailwind : `ui-monospace, SFMono-Regular, Menlo, Monaco,
/// Consolas, "Liberation Mono", …`) — celle que la référence trouve sur chaque système : Menlo sur
/// macOS, Consolas sous Windows, Liberation Mono sous Linux.
pub const FONT_MONO: &str = if cfg!(target_os = "macos") {
    "Menlo"
} else if cfg!(windows) {
    "Consolas"
} else {
    "Liberation Mono"
};

// Graisses Tailwind (`font-*`) et celles des titres du preset.
/// Dans `FONT_TITLE` seulement.
pub const WEIGHT_LIGHT: FontWeight = FontWeight(300.0);
pub const WEIGHT_NORMAL: FontWeight = FontWeight(400.0);
pub const WEIGHT_MEDIUM: FontWeight = FontWeight(500.0);
pub const WEIGHT_SEMIBOLD: FontWeight = FontWeight(600.0);
pub const WEIGHT_650: FontWeight = FontWeight(650.0);
pub const WEIGHT_BOLD: FontWeight = FontWeight(700.0);
pub const WEIGHT_740: FontWeight = FontWeight(740.0);
pub const WEIGHT_780: FontWeight = FontWeight(780.0);
pub const WEIGHT_EXTRABOLD: FontWeight = FontWeight(800.0);

/// Une taille de texte : corps, interligne (en points), graisse, famille.
#[derive(Clone, Copy, Debug)]
pub struct TextScale {
    pub size: Pixels,
    pub line_height: Pixels,
    /// `None` : la graisse héritée (une classe `text-*` de Tailwind n'en pose pas).
    pub weight: Option<FontWeight>,
    pub display: bool,
    /// Interlettrage du web, en em — documenté, NON rendu (GPUI n'en a pas).
    pub tracking_em: f32,
}

const fn plain(size: f32, line_height: f32) -> TextScale {
    TextScale {
        size: px(size),
        line_height: px(line_height),
        weight: None,
        display: false,
        tracking_em: 0.0,
    }
}

/// `.h4` : le titre d'un panneau, d'une carte — la police du texte, grasse.
pub const H4: TextScale = TextScale {
    size: px(16.0),
    line_height: px(21.6),
    weight: Some(WEIGHT_650),
    display: false,
    tracking_em: 0.0,
};

/// Les titres du preset : interligne RELATIF au corps.
const fn display(size: f32, leading: f32, weight: f32, tracking_em: f32) -> TextScale {
    TextScale {
        size: px(size),
        line_height: px(size * leading),
        weight: Some(FontWeight(weight)),
        display: true,
        tracking_em,
    }
}

// ── Échelle par défaut de Tailwind 3 (`text-xs` … `text-7xl`) ─────────────
pub const TEXT_XS: TextScale = plain(12.0, 16.0);
pub const TEXT_SM: TextScale = plain(14.0, 20.0);
pub const TEXT_BASE: TextScale = plain(16.0, 24.0);
pub const TEXT_LG: TextScale = plain(18.0, 28.0);
pub const TEXT_XL: TextScale = plain(20.0, 28.0);
pub const TEXT_2XL: TextScale = plain(24.0, 32.0);
pub const TEXT_3XL: TextScale = plain(30.0, 36.0);
pub const TEXT_4XL: TextScale = plain(36.0, 40.0);
pub const TEXT_5XL: TextScale = plain(48.0, 48.0);
pub const TEXT_6XL: TextScale = plain(60.0, 60.0);
pub const TEXT_7XL: TextScale = plain(72.0, 72.0);

// ── Le preset du thème (`packages/theme/src/tailwind/preset.ts`), en étroit : une condensée se lit
// un cran plus grande à largeur égale. `HEADING_3` est un titre de PANNEAU : le `.h4` de la maquette.
pub const DISPLAY_1: TextScale = display(84.0, 0.88, 800.0, -0.035);
pub const DISPLAY_2: TextScale = display(54.0, 0.96, 800.0, -0.03);
pub const DISPLAY_3: TextScale = display(38.0, 1.0, 800.0, -0.025);
pub const HEADING_1: TextScale = display(27.0, 1.05, 700.0, -0.02);
pub const HEADING_2: TextScale = display(23.0, 1.1, 700.0, -0.015);
pub const HEADING_3: TextScale = H4;

// ── Tailles nommées du thème (`typography.ts` : body, caption…) ───────────
pub const SIZE_BODY: Pixels = px(15.0);
pub const SIZE_BODY_LG: Pixels = px(16.0);
pub const SIZE_CAPTION: Pixels = px(13.0);
pub const SIZE_SMALL: Pixels = px(11.0);
pub const SIZE_BADGE: Pixels = px(10.0);

/// Un `rem` du web vaut 16 points.
pub fn rem(value: f32) -> Rems {
    gpui::rems(value)
}

/// `.text_scale(theme::HEADING_2)` sur tout élément stylable : taille,
/// interligne, graisse et famille d'un coup. La famille des titres n'est
/// posée que pour une échelle `display` ; sinon elle s'hérite.
pub trait TextScaleExt: Styled + Sized {
    fn text_scale(self, scale: TextScale) -> Self {
        let mut this = self.text_size(scale.size).line_height(scale.line_height);
        if let Some(weight) = scale.weight {
            this = this.font_weight(weight);
        }
        if scale.display {
            this = this.font_family(title_family(scale.size));
            this.text_style().font_fallbacks = super::title_fallbacks();
        }
        this
    }
}

impl<E: Styled> TextScaleExt for E {}
