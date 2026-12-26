//! LES COULEURS D'UN LIEU telles qu'une app les reçoit, dans un schéma : la palette, le dégradé des gestes
//! principaux et ce que seul un téléphone ou une tablette pose (son verre, ses images). PUR.
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::color::Srgb;
use super::handheld::Handheld;
use super::oklch::oklch;
use super::palette::Palette;
use super::skin::Skin;

/// Les arrêts du dégradé d'un geste principal, à égale distance.
const STOPS: usize = 5;

/// Le remplissage d'un geste principal. Le dégradé natif d'un téléphone va en ligne droite et traverserait un
/// gris-brun : ses arrêts sont pris le long des TEINTES (`Action::at`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "AppearanceAction")]
pub struct ActionFill {
    #[ts(type = "Array<string>")]
    pub stops: [Srgb; STOPS],
    /// L'encre qui se lit sur tout le dégradé.
    pub ink: Srgb,
}

/// Ce que la maquette du mobile ajoute aux rôles du bureau.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AppearanceMaterial")]
pub struct Material {
    /// Le verre d'un bouton ou d'un avis, posé sur un flou.
    pub glass: Srgb,
    /// Celui de la barre du bas et de la colonne : un peu plus tenu.
    pub glass_bar: Srgb,
    /// À la place du verre, quand l'appareil réduit la transparence ou ne sait pas flouter.
    pub glass_solid: Srgb,
    /// Le reflet du bord haut d'un verre, et son contour.
    pub rim: Srgb,
    pub rim_soft: Srgb,
    /// Le bas d'une image et la scène d'un film. En sombre, elle finit à la couleur de la page ; en clair elle n'a
    /// rien à rejoindre : sombre encore, mais à la couleur du film, pas un trou presque noir.
    pub stage: Srgb,
    /// Le fond d'une note ou d'un repère posé sur une affiche, et ce qui s'y écrit.
    pub badge: Srgb,
    pub on_media: Srgb,
    pub on_media_secondary: Srgb,
    pub on_media_muted: Srgb,
    /// L'étoile d'une note, la même dans toutes les peaux ; sur une page claire, un or assez profond pour se voir.
    /// Sur une image : celle du sombre.
    pub star: Srgb,
}

impl Material {
    /// `palette` : celle du même schéma ; un verre clair est au ton de ses panneaux, il n'éblouit pas.
    pub fn of(skin: Skin, palette: &Palette, light: bool) -> Self {
        // Une peau neutre garde un verre neutre.
        let tint = |chroma: f32| chroma.min(skin.chroma);
        let glass = |l: f32, chroma: f32, a: f32| oklch(l, chroma, skin.hue, a);
        let (clear, bar, solid) = if light {
            let panel = palette.surface_1;
            (panel.fade(0.66), panel.fade(0.78), panel.fade(0.96))
        } else {
            (
                glass(0.25, skin.chroma * 0.9, 0.5),
                glass(0.27, skin.chroma * 0.95, 0.62),
                glass(0.22, skin.chroma * 0.9, 0.93),
            )
        };
        Self {
            glass: clear,
            glass_bar: bar,
            glass_solid: solid,
            rim: Srgb::WHITE.fade(if light { 0.8 } else { 0.26 }),
            rim_soft: if light {
                glass(0.3, tint(0.03), 0.12)
            } else {
                Srgb::WHITE.fade(0.1)
            },
            stage: if light {
                glass(0.28, (skin.chroma * 1.2).min(0.12), 1.0)
            } else {
                palette.surface_0
            },
            badge: glass(0.14, tint(0.02), 0.78),
            on_media: Srgb::WHITE,
            on_media_secondary: Srgb::WHITE.fade(0.8),
            on_media_muted: Srgb::WHITE.fade(0.3),
            star: if light {
                oklch(0.58, 0.125, 76.0, 1.0)
            } else {
                Srgb::hex(0xff_d166)
            },
        }
    }
}

/// Toutes les couleurs d'un lieu, dans un schéma : un objet plat, un rôle → une couleur, et `action`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "AppearanceColors")]
pub struct Colors {
    #[serde(flatten)]
    #[ts(flatten)]
    pub palette: Palette,
    #[serde(flatten)]
    #[ts(flatten)]
    pub material: Material,
    pub action: ActionFill,
}

impl Colors {
    fn of(hand: &Handheld, light: bool) -> Self {
        let action = hand.look.action[usize::from(light)];
        let palette = hand.palette(light);
        Self {
            palette,
            material: Material::of(hand.look.skin, &palette, light),
            action: ActionFill {
                stops: std::array::from_fn(|i| action.at(i as f32 / (STOPS - 1) as f32)),
                ink: action.ink,
            },
        }
    }
}

/// Les deux schémas d'un lieu : l'app passe de l'un à l'autre sans rien redemander.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "AppearanceSchemes")]
pub struct Schemes {
    pub dark: Colors,
    pub light: Colors,
}

impl Schemes {
    pub fn of(hand: &Handheld) -> Self {
        Self {
            dark: Colors::of(hand, false),
            light: Colors::of(hand, true),
        }
    }

    /// Sur une vidéo : sombre dans les deux schémas.
    pub fn always_dark(hand: &Handheld) -> Self {
        let dark = Colors::of(hand, false);
        Self { dark, light: dark }
    }
}

/// L'arc-en-ciel d'une glissière de teinte, de 0 à 360 degrés, en treize arrêts à égale distance.
pub fn hue_track() -> Vec<Srgb> {
    (0..=12).map(|i| oklch(0.74, 0.16, i as f32 * 30.0, 1.0)).collect()
}
