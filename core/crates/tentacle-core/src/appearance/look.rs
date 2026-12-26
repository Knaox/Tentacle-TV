//! CE QU'UN LIEU PORTE : le mélange entre le thème de l'utilisateur et le film à l'écran, selon ce qu'il
//! veut qu'il se passe entre eux. PUR.
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::action::Action;
use super::color::Srgb;
use super::oklch::oklch;
use super::skin::Skin;

/// Ce qui se passe quand un film est à l'écran.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AppearanceFilmMode")]
pub enum FilmMode {
    /// « Garder mon thème ».
    Keep,
    /// « Mélanger » : la colonne et le départ des dégradés au thème, la page au film.
    #[default]
    Blend,
    /// « Prendre ses couleurs » : tout au film.
    Take,
}

impl FilmMode {
    /// Dans l'ordre où ils se présentent.
    pub const ALL: [Self; 3] = [Self::Keep, Self::Blend, Self::Take];

    /// Le nom gardé sur l'appareil : jamais renommé.
    pub fn id(self) -> &'static str {
        match self {
            Self::Keep => "keep",
            Self::Blend => "blend",
            Self::Take => "take",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mode| mode.id() == id)
    }
}

/// Où se posent les couleurs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AppearancePlace")]
pub enum Place {
    /// Une page : le thème à demi-voix au repos ; un film l'habille.
    #[default]
    Page,
    /// Une page qui porte le thème à PLEINE voix (Apparence, Famille, À propos) ; un film l'emporte.
    Own,
    /// Le cadre de l'app (la colonne, la barre) : le thème, sauf si le film prend toute la place.
    Frame,
    /// Ce qui se pose sur une vidéo : du graphite, toujours sombre, jamais du violet.
    Video,
}

/// Ce dont un habit se tire, et ce qui se mélange pendant un passage.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub skin: Skin,
    /// Sombre, clair.
    pub action: [Action; 2],
}

impl Look {
    fn blended(skin: Skin, theme: Skin, film: Option<Skin>) -> Self {
        Self {
            skin,
            action: [Action::blend(theme, film); 2],
        }
    }

    fn solid(skin: Skin) -> Self {
        Self {
            skin,
            action: [Action::solid(skin, false), Action::solid(skin, true)],
        }
    }

    pub fn of(place: Place, theme: Skin, film: Option<Skin>, mode: FilmMode) -> Self {
        match (place, film) {
            (Place::Own, None) | (Place::Frame, _) => Self::frame(theme, film, mode),
            (Place::Page | Place::Own, _) => Self::page(theme, film, mode),
            (Place::Video, _) => Self::video(film),
        }
    }

    /// La PAGE : le thème à demi-voix au repos ; un film l'habille selon `mode`.
    pub fn page(theme: Skin, film: Option<Skin>, mode: FilmMode) -> Self {
        match (film, mode) {
            (None, _) => Self::blended(theme.quiet(), theme, None),
            (Some(_), FilmMode::Keep) => Self::blended(theme, theme, None),
            (Some(film), FilmMode::Blend) => Self::blended(film.stage(), theme, Some(film)),
            (Some(film), FilmMode::Take) => Self::solid(film),
        }
    }

    /// Le CADRE (la colonne) : le thème, sauf si le film prend toute la place.
    pub fn frame(theme: Skin, film: Option<Skin>, mode: FilmMode) -> Self {
        match (film, mode) {
            (Some(film), FilmMode::Take) => Self::solid(film),
            _ => Self::blended(theme, theme, None),
        }
    }

    /// Ce qui se pose sur une VIDÉO : du graphite, et la couleur vive du film s'il y en a un.
    pub fn video(film: Option<Skin>) -> Self {
        Self::solid(film.map_or(Skin::GRAPHITE, Skin::over_video))
    }

    /// Le même, sombre dans les deux schémas : la scène d'un film, ce qui se pose sur une vidéo.
    pub fn darkened(self) -> Self {
        Self {
            action: [self.action[0]; 2],
            ..self
        }
    }

    pub fn mix(self, to: Self, t: f32) -> Self {
        Self {
            skin: self.skin.mix(to.skin, t),
            action: std::array::from_fn(|i| self.action[i].mix(to.action[i], t)),
        }
    }
}

/// Le bord gauche d'une scène, contre la colonne : il se souvient d'elle, sauf si le film prend tout.
/// `None` : l'aplat de la page.
pub fn scene_edge(theme: Skin, film: Option<Skin>, mode: FilmMode) -> Option<Srgb> {
    matches!((film, mode), (Some(_), FilmMode::Keep | FilmMode::Blend))
        .then(|| oklch(0.2, (theme.chroma * 1.25).min(0.1), theme.hue, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILM: Skin = Skin::new(208.0, 0.062, 32.0, 0.165, 0.72);

    #[test]
    fn the_name_that_is_kept_is_the_one_that_crosses_the_door() {
        for mode in FilmMode::ALL {
            assert_eq!(serde_json::to_value(mode).unwrap(), mode.id());
            assert_eq!(FilmMode::from_id(mode.id()), Some(mode));
        }
        assert_eq!(FilmMode::from_id("autre"), None);
    }

    #[test]
    fn each_place_wears_its_own() {
        let of = |place, film| Look::of(place, Skin::BRAND, film, FilmMode::Blend).skin;
        assert_eq!(of(Place::Page, None), Skin::BRAND.quiet());
        assert_eq!(of(Place::Own, None), Skin::BRAND);
        for place in [Place::Page, Place::Own] {
            assert_eq!(of(place, Some(FILM)), FILM.stage());
        }
        assert_eq!(of(Place::Frame, Some(FILM)), Skin::BRAND);
        assert_eq!(of(Place::Video, None), Skin::GRAPHITE);
        assert_eq!(of(Place::Video, Some(FILM)), FILM.over_video());
        let taken = Look::of(Place::Frame, Skin::BRAND, Some(FILM), FilmMode::Take);
        assert_eq!(taken.skin, FILM);
    }

    #[test]
    fn a_scene_remembers_the_frame_unless_the_film_takes_all() {
        let edge = |film, mode| scene_edge(Skin::BRAND, film, mode);
        assert!(edge(Some(FILM), FilmMode::Blend).is_some());
        assert_eq!(edge(Some(FILM), FilmMode::Take), None);
        assert_eq!(edge(None, FilmMode::Blend), None);
    }
}
