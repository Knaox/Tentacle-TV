//! UN TITRE HORS BIBLIOTHÈQUE sur LA carte (`TitleCard`) : il s'ouvre, joue sa bande-annonce, prend ses couleurs
//! et se légende comme un titre présent. Ce que Jellyfin aurait dit, c'est l'hôte qui le dit (`OutsideFace`) :
//! ses faits, ses pastilles, ses gestes, dans les mots de l'extension. Un geste lui revient (`Hand`) ; rien n'est
//! décidé ici, et rien n'y est propre à une extension.
//!
//! ```ignore
//! let card = TitleCard::outside("rangee.603", OutsideTitle { key, name, .. }.model(), Outside::new(face, hand),
//!     |card| card.in_rail(), window, cx);          // gardée tant qu'elle est dessinée, relue à chaque rendu
//! card.update(cx, |card, cx| card.set_width(px(178.0), cx));
//! ```
mod card;
mod gestures;
mod title;

use std::rc::Rc;

use gpui::{AnyElement, App, Pixels, Rgba, SharedString, Size, Window};
use tentacle_client::{CardMarkers, CardModel, MediaItem, WatchStatus};

pub use title::{TitleRef, title_of};

use crate::Icon;

/// Ce qu'on fait d'une carte dont l'hôte tient les gestes.
#[derive(Clone, Debug, PartialEq)]
pub enum OutsideAct {
    /// Le pointeur vient de s'y poser : l'hôte peut lire ce qui lui manque (la note du compte).
    Aimed,
    /// Son clic.
    Open,
    /// Un geste (`OutsideGesture::id`).
    Gesture(SharedString),
    /// Le demi-cran d'étoile choisi (1 à 10) ; celui déjà posé retire la note.
    Rate(u8),
}

pub type Hand = Rc<dyn Fn(OutsideAct, &mut App)>;

/// Un geste de la carte, dans l'ordre de l'hôte.
#[derive(Clone, Debug, PartialEq)]
pub struct OutsideGesture {
    pub id: SharedString,
    /// Ses mots, quand la place les permet (« Demander ») : le premier geste seulement.
    pub words: String,
    /// Sa bulle (« Demander — Dune »).
    pub label: String,
    pub glyph: Icon,
    /// Le geste principal : en tête, aux couleurs du film, avec ses mots.
    pub leads: bool,
    /// Une bascule allumée.
    pub on: bool,
    /// Parti, pas encore revenu.
    pub busy: bool,
}

/// Une pastille posée sur l'image, en haut à gauche.
#[derive(Clone, Debug, PartialEq)]
pub struct OutsideBadge {
    pub label: String,
    pub ink: Rgba,
}

/// Ce que l'hôte dit du titre.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OutsideFace {
    /// Son identité TMDB : sa bande-annonce. Sans elle, pas d'aperçu.
    pub title: Option<TitleRef>,
    /// Ses lignes sous l'image, après son nom.
    pub caption: Vec<String>,
    /// « 2021 · Film », en tête de son volet et sur sa bande-annonce.
    pub facts: String,
    /// Où il en est (« Il manque 2 saisons ») : des étiquettes dans son volet.
    pub states: Vec<String>,
    pub badges: Vec<OutsideBadge>,
    pub gestures: Vec<OutsideGesture>,
    /// `Some` : on peut le noter ; dedans, la note du compte.
    pub stars: Option<Option<u8>>,
    /// Son clic mène quelque part.
    pub opens: bool,
    /// L'hôte écrit lui-même ce qui est sous l'image : la carte n'y met rien.
    pub bare: bool,
    /// Un bandeau posé par l'hôte au pied de l'image (`Dress::over`) : ce que la carte y pose monte d'autant.
    pub foot: f32,
    /// Ce que son habillage montre a changé (il ne se compare pas).
    pub revision: u64,
}

/// Un calque que l'hôte dessine, à la taille de l'image.
pub type Layer = Rc<dyn Fn(Size<Pixels>, &mut Window, &mut App) -> Option<AnyElement>>;

/// Ce que l'hôte dessine lui-même.
#[derive(Clone, Default)]
pub struct Dress {
    /// À la place de l'image (une affiche qui reprend ses couleurs).
    pub picture: Option<Layer>,
    /// Par-dessus (un bandeau d'état).
    pub over: Option<Layer>,
    /// Sous la légende (des logos, une progression).
    pub under: Option<Layer>,
    /// Au bout du plateau (un menu « ⋯ » pour les gestes sans icône).
    pub more: Option<Layer>,
}

/// Un titre hors bibliothèque, tel que sa carte le porte.
#[derive(Clone)]
pub struct Outside {
    pub face: OutsideFace,
    pub hand: Hand,
    pub dress: Dress,
}

impl Outside {
    pub fn new(face: OutsideFace, hand: Hand) -> Self {
        Self {
            face,
            hand,
            dress: Dress::default(),
        }
    }

    pub fn dressed(mut self, dress: Dress) -> Self {
        self.dress = dress;
        self
    }
}

/// Ce qu'on sait d'un tel titre, là où la bibliothèque donnerait un modèle.
#[derive(Clone, Debug, Default)]
pub struct OutsideTitle {
    /// Sa clé dans sa liste (« movie:603 », ou celle de l'hôte).
    pub key: String,
    pub name: String,
    pub series: bool,
    pub year: Option<i32>,
    pub overview: Option<String>,
    pub poster_url: Option<String>,
    /// Son image 16:9, si l'hôte en a une.
    pub banner_url: Option<String>,
    pub logo_url: Option<String>,
    /// Sa note publique, de 0 à 10.
    pub vote: Option<f64>,
}

impl OutsideTitle {
    pub fn model(self) -> CardModel {
        let kind = if self.series { "Series" } else { "Movie" };
        CardModel {
            item: MediaItem {
                id: self.key.clone(),
                name: self.name,
                r#type: kind.to_owned(),
                production_year: self.year,
                overview: self.overview.filter(|text| !text.trim().is_empty()),
                ..MediaItem::default()
            },
            markers: CardMarkers {
                community_rating: self.vote.filter(|vote| *vote > 0.0),
                user_score: None,
                statuses: Vec::new(),
                device: None,
            },
            markers_empty: false,
            marker_label_parts: Vec::new(),
            list_target_id: self.key.clone(),
            key: self.key,
            banner: None,
            poster: None,
            logo: None,
            banner_url: self.banner_url,
            poster_url: self.poster_url,
            logo_url: self.logo_url,
            banner_halo_url: None,
            watch_status: WatchStatus::Unwatched,
            progress_percent: 0.0,
            quality_badges: None,
            latest_caption: None,
            episode_code: None,
            detail_query: String::new(),
            runtime_label: None,
            resume_frame: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_title_of_nowhere_makes_an_ordinary_card() {
        let title = OutsideTitle {
            key: "tv:1399".into(),
            name: "Une série".into(),
            series: true,
            year: Some(2011),
            overview: Some("  ".into()),
            vote: Some(0.0),
            ..OutsideTitle::default()
        };
        let model = title.model();
        assert_eq!((model.key.as_str(), model.item.r#type.as_str()), ("tv:1399", "Series"));
        // Ni résumé vide, ni note nulle.
        assert_eq!((model.item.overview, model.markers.community_rating), (None, None));
    }
}
