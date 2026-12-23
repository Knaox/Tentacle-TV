//! Les COTES d'une fiche (`.film`, `.page` de la maquette), d'après la place de la page.
use gpui::Window;
use tentacle_gpui_kit::page;

/// Les marges du contenu (`page::PAD_LEFT`, `PAD_RIGHT`), en points nus.
pub const PAD_LEFT: f32 = 34.0;
pub const PAD_RIGHT: f32 = 40.0;
/// La scène : neuf dixièmes de la fenêtre, jamais moins que la plus petite fenêtre : l'image y respire et
/// les gestes restent en vue.
const SCENE_SHARE: f32 = 0.9;
const SCENE_FLOOR: f32 = 600.0;
/// L'affiche qui fait la scène : la moitié de la fenêtre, bornée, et agrandie d'un quart.
const POSTER_SHARE: f32 = 0.5;
const POSTER_CEILING: f32 = 720.0;
pub const POSTER_ZOOM: f32 = 1.26;

#[derive(Clone, Copy, Debug)]
pub struct Geometry {
    /// La largeur de la page, colonne retranchée.
    pub width: f32,
    /// Ce que l'image prend de plus à gauche : elle passe SOUS la colonne.
    pub bleed: f32,
    /// De même à droite : jusqu'au bord, sous la barre de défilement.
    pub bleed_right: f32,
    /// La hauteur de la fenêtre, et celle de la scène.
    pub window_height: f32,
    pub scene_height: f32,
}

impl Geometry {
    pub fn of(window: &Window) -> Self {
        let window_height = f32::from(page::height(window));
        Self {
            width: f32::from(page::width(window)),
            bleed: f32::from(page::bleed()),
            bleed_right: f32::from(page::bleed_right()),
            window_height,
            scene_height: (window_height * SCENE_SHARE).max(SCENE_FLOOR),
        }
    }

    /// La largeur du contenu, marges retranchées.
    pub fn content(&self) -> f32 {
        (self.width - PAD_LEFT - PAD_RIGHT).max(0.0)
    }

    /// La largeur de l'affiche quand elle fait la scène.
    pub fn poster_width(&self) -> f32 {
        ((self.width + self.bleed + self.bleed_right) * POSTER_SHARE).min(POSTER_CEILING)
    }

    /// Une fenêtre étroite : les lignes d'épisode se serrent.
    pub fn narrow(&self) -> bool {
        self.content() < 760.0
    }
}
