//! LE FILM à l'écran, vu par l'habillage : son titre, ses chapitres et sa couleur vive. Relu
//! quand le titre change, jamais à chaque image. Rien ici ne demande quoi que ce soit au serveur.

use std::collections::HashSet;
use std::rc::Rc;

use gpui::{Context, SharedString};
use tentacle_client::PlaybackWatchItem;
use tentacle_gpui_kit::ribbon::{self, RibbonSource};
use tentacle_gpui_kit::theme;

use super::PlayerStage;
use crate::chrome::chapters::{self, Chapter};
use crate::chrome::peek::Peek;
use crate::chrome::poster::Backdrop;
use crate::chrome::top::Heading;

#[derive(Default)]
pub(super) struct Film {
    watch: Option<Rc<PlaybackWatchItem>>,
    pub heading: Heading,
    pub chapters: Vec<Chapter>,
    /// Son ruban, que d'AUTRES écrans montrent (sa fiche, ses reprises) : les vignettes décodées ici l'instruisent.
    ribbon: Option<RibbonSource>,
    /// L'image dont le film tire ses couleurs.
    picture: Option<String>,
    /// Celles qui remplissent l'attente et les pannes.
    pub backdrop: Backdrop,
    /// Les planches de vignettes déjà lues dans son ruban.
    harvested: HashSet<usize>,
}

impl Film {
    /// Un titre sans aucune image — une fois qu'on le SAIT : avant la réponse du moteur, on n'en sait rien.
    pub fn bare(&self) -> bool {
        self.watch.is_some() && self.backdrop.near.is_none() && self.backdrop.full.is_none()
    }

    /// Le nom du chapitre où l'on est à `seconds`.
    pub fn chapter_at(&self, seconds: f64) -> Option<SharedString> {
        chapters::at(&self.chapters, seconds).map(|chapter| chapter.label().into())
    }

    /// L'instant visé par le pointeur, sur un film de `duration` secondes.
    pub fn peek(&self, fraction: f32, duration: f64) -> Peek {
        let seconds = f64::from(fraction) * duration;
        Peek {
            fraction,
            seconds,
            chapter: self.chapter_at(seconds),
        }
    }
}

impl PlayerStage {
    /// Au rendu : le titre a-t-il changé ? Et le film dit sa couleur à l'app (la coche d'un panneau) :
    /// la coquille l'oublie à chaque navigation, il se redit donc ici — ce qui ne coûte rien deux fois.
    pub(super) fn follow_film(&mut self, cx: &mut Context<Self>) {
        let Some(playing) = &self.playing else { return };
        let watch = match &playing.session.read(cx).watch {
            Some(Ok(watch)) => Some(watch.clone()),
            _ => None,
        };
        let item = playing.target.item_id.clone();
        let same = match (&watch, &self.film.watch) {
            (Some(now), Some(known)) => Rc::ptr_eq(now, known),
            (None, None) => self.film.ribbon.is_some(),
            _ => false,
        };
        if !same {
            // L'image que la page de départ montrait déjà, d'abord : ses couleurs sont connues, elles ne changent
            // pas quand la réponse du moteur arrive.
            let backdrop = Backdrop {
                here: self.arrived.here.clone(),
                carried: false,
                near: self.arrived.image.clone(),
                full: (self.arrived.address.clone())
                    .or_else(|| watch.as_ref().and_then(|watch| watch.poster_url.clone())),
                whole: self.arrived.address.is_some(),
            };
            let picture = backdrop.near.clone().or_else(|| backdrop.full.clone());
            self.film = Film {
                heading: Heading::of(watch.as_deref()),
                chapters: watch
                    .as_ref()
                    .map(|watch| chapters::of(&watch.chapters))
                    .unwrap_or_default(),
                ribbon: Some(RibbonSource::new(&item, picture.as_deref())),
                picture,
                backdrop,
                harvested: HashSet::new(),
                watch,
            };
        }
        theme::film::show(self.film.picture.as_deref(), cx);
    }

    /// Une planche de vignettes est décodée : ses couleurs sont entrées dans la bobine du titre, le
    /// ruban se relit — une fois par planche.
    pub(super) fn harvested(&mut self, sheet: usize, cx: &mut Context<Self>) {
        if self.film.harvested.insert(sheet)
            && let Some(source) = &self.film.ribbon
        {
            ribbon::refresh(source, cx);
        }
    }
}
