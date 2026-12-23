//! Les COTES de la scène, d'après la fenêtre — `detailStageGeometry.ts` et les paliers de
//! Tailwind que les classes de la fiche emploient (`sm` 640, `md` 768, `xl` 1280).
use gpui::Window;
use tentacle_gpui_kit::page;
use tentacle_gpui_kit::theme::{self, ThemeMode};

/// Le débord de la boîte IMAGE sous la scène, où se fait le fondu vers la page (sombre seulement).
const BOX_OVERFLOW: f32 = 260.0;
/// Le plancher de la scène (`max(100svh, 640px)`).
const STAGE_FLOOR: f32 = 640.0;

#[derive(Clone, Copy, Debug)]
pub struct Geometry {
    /// La largeur de la page.
    pub width: f32,
    /// Ce que son image prend de plus à gauche : elle passe SOUS la colonne (`page::claim_bleed`).
    pub bleed: f32,
    /// `min-h-[max(100svh,640px)]` : la fenêtre ENTIÈRE (bandeau compris), comme `100svh` sous CEF.
    pub stage_min_height: f32,
    /// La boîte image : la scène et son débord (sombre) ; la scène seule, coins du bas arrondis (clair).
    pub box_height: f32,
    pub light: bool,
    /// `px-5 md:px-12 xl:px-16`.
    pub padding_x: f32,
    /// `pb-10 md:pb-14`.
    pub padding_bottom: f32,
    /// `gap-8 xl:gap-12`.
    pub gap: f32,
    /// L'affiche : `hidden sm:block w-40 md:w-52 xl:w-60` ; un épisode : `w-72 md:w-[22rem] xl:w-[26rem]`.
    pub poster_width: Option<f32>,
    pub episode_width: Option<f32>,
    /// Le logo : `max-h-28 md:max-h-36 xl:max-h-44`.
    pub logo_max_height: f32,
    /// Les coins : `px-4 pt-4 md:px-8 md:pt-8`.
    pub corner_inset: f32,
    /// `xl` : le plus grand corps du titre.
    pub xl: bool,
    pub md: bool,
}

impl Geometry {
    pub fn of(window: &Window) -> Self {
        let viewport = window.viewport_size();
        // La place de la page : à droite de la colonne, moins la gouttière de défilement.
        let width = f32::from(page::width(window));
        let stage_min_height = f32::from(viewport.height).max(STAGE_FLOOR);
        let light = theme::mode() == ThemeMode::Light;
        let (sm, md, xl) = (width >= 640.0, width >= 768.0, width >= 1280.0);
        let pick = |base: f32, medium: f32, large: f32| {
            if xl {
                large
            } else if md {
                medium
            } else {
                base
            }
        };
        Self {
            width,
            bleed: f32::from(page::bleed()),
            stage_min_height,
            box_height: if light {
                stage_min_height
            } else {
                stage_min_height + BOX_OVERFLOW
            },
            light,
            padding_x: pick(20.0, 48.0, 64.0),
            padding_bottom: pick(40.0, 56.0, 56.0),
            gap: pick(32.0, 32.0, 48.0),
            poster_width: sm.then(|| pick(160.0, 208.0, 240.0)),
            episode_width: sm.then(|| pick(288.0, 352.0, 416.0)),
            logo_max_height: pick(112.0, 144.0, 176.0),
            corner_inset: pick(16.0, 32.0, 32.0),
            xl,
            md,
        }
    }

    /// La largeur de l'image et de ses voiles, colonne comprise.
    pub fn picture_width(&self) -> f32 {
        self.width + self.bleed
    }

    /// La boîte de la LUEUR : la scène plus 410 (`DETAIL_STAGE_GLOW_BOX`).
    pub fn glow_height(&self) -> f32 {
        self.stage_min_height + 410.0
    }
}
