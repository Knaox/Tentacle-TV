//! Ce qui traverse la porte de `appearance` : les demandes et les réponses, en lot.
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::color::Srgb;
use super::colors::Schemes;
use super::look::{FilmMode, Place};
use super::picture::{TINTS, Tone};
use super::skin::Skin;

/// Les couleurs d'un lieu, à demander. Sans thème ni façon : ceux que le profil a choisis.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export, optional_fields)]
pub struct AppearanceLookAsk {
    /// Une page, d'office.
    pub place: Option<Place>,
    /// Les images du titre à l'écran, dans l'ordre : le décor, puis l'affiche.
    pub pictures: Option<Vec<String>>,
    /// Une peau déjà connue, à la place d'images (une teinte choisie, un spectre survolé).
    pub film: Option<Skin>,
    /// Un thème essayé sans être gardé : un curseur qu'on tire.
    pub theme: Option<Skin>,
    pub film_mode: Option<FilmMode>,
}

/// Les couleurs d'un lieu.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AppearanceLook {
    /// La peau du titre qui l'habille ; `null` : le thème seul.
    pub film: Option<Skin>,
    /// Les images dont l'app doit donner les pixels (`appearance.learn`) pour que ces couleurs soient les
    /// bonnes. Vide : elles le sont.
    pub wants: Vec<String>,
    #[serde(flatten)]
    #[ts(flatten)]
    pub schemes: Schemes,
}

/// Un thème : ses cinq nombres, son code à partager, et le thème prêt qu'il est, s'il en est un.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AppearanceTheme {
    pub skin: Skin,
    pub code: String,
    /// `ink`, `lagoon`… : son nom se lit par la clé i18n `theme.<id>`. `null` : un thème à soi.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub ready: Option<crate::wire::FixedStr>,
}

/// Un thème prêt et ses couleurs, pour sa miniature.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AppearanceReadyTheme {
    #[serde(flatten)]
    #[ts(flatten)]
    pub theme: AppearanceTheme,
    #[serde(flatten)]
    #[ts(flatten)]
    pub schemes: Schemes,
}

/// La page « Vos couleurs » : les thèmes prêts, et de quoi dessiner les curseurs.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AppearanceThemes {
    pub ready: Vec<AppearanceReadyTheme>,
    pub max_chroma: f32,
    pub max_key_chroma: f32,
    pub min_key_light: f32,
    pub max_key_light: f32,
    /// Sous la première, une couleur vive est grise : lui choisir une teinte lui donne la seconde.
    pub key_wakes_under: f32,
    pub key_awake: f32,
    /// L'arc-en-ciel d'un curseur de teinte, de 0 à 360 degrés, à égale distance.
    pub hue_track: Vec<Srgb>,
}

/// Ce que le profil a choisi, gardé sur l'appareil.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AppearanceChoice {
    pub theme: AppearanceTheme,
    pub film_mode: FilmMode,
}

/// Le ton d'une affiche : la couleur qui y tient le plus de place.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AppearanceTone {
    /// La teinte qui domine, en degrés ; `null` : une affiche grise.
    pub hue: Option<f32>,
    /// Sa clarté moyenne, 0 à 1.
    pub light: f32,
    /// Seize de ses couleurs, du haut vers le bas, pour son trait dans un spectre.
    pub tints: Vec<Srgb>,
}

impl From<Tone> for AppearanceTone {
    fn from(tone: Tone) -> Self {
        let mut tints = Vec::with_capacity(TINTS);
        for [r, g, b] in tone.tints {
            tints.push(Srgb::hex(u32::from_be_bytes([0, r, g, b])));
        }
        Self {
            hue: tone.hue,
            light: tone.light,
            tints,
        }
    }
}

/// Ce qu'on sait d'une image.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AppearancePicture {
    pub url: String,
    /// Faut-il donner ses pixels (`appearance.learn`) ? Faux aussi pour une image illisible : on n'y revient pas.
    pub wanted: bool,
    pub skin: Option<Skin>,
    pub tone: Option<AppearanceTone>,
}
