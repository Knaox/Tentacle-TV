//! L'ATTENTE de la scène — l'écran de chargement et sa sortie, tant que la première image n'est
//! pas là — et ce qu'elle montre AVANT la réponse du moteur : ce que la page de départ sait déjà
//! du titre (`kit::arrival`, la remise de socle). La carte cliquée remet son modèle juste avant
//! d'ouvrir le lecteur (`arrival::hand_over(cx, &id, card.clone())` puis
//! `route::navigate("/watch/<id>")`) ; l'attente en tire le titre, sa ligne d'épisode et son
//! image dès la première image, comme CEF que le cache de requêtes du web (`useItem`) sert
//! aussitôt. La réponse du moteur prend la place dès qu'elle est là.

use gpui::{App, Context, Div, Entity, ParentElement, SharedString, StatefulInteractiveElement, Styled, Window, div};
use tentacle_client::{CardModel, FicheCard};
use tentacle_gpui_kit::arrival;

use super::PlayerStage;
use crate::chrome::View;
use crate::chrome::loading::{Loading, loading};
use crate::chrome::poster::{Backdrop, Here};
use crate::chrome::tokens::{HEAD_INLINE, head_top};
use crate::chrome::top::back;
use crate::session::WatchSession;

/// Ce que l'attente sait du titre avant le moteur.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Arrived {
    pub title: Option<SharedString>,
    pub subtitle: Option<SharedString>,
    pub image: Option<String>,
    /// L'image d'où le film s'ouvre, déjà décodée.
    pub here: Here,
}

impl Arrived {
    /// La remise de la page de départ pour ce titre, s'il y en a une (lecture non destructive,
    /// bornée dans le temps par le kit).
    /// Une carte de bibliothèque (`CardModel` : accueil, rangées, fiche) ou une carte de la fiche
    /// (`FicheCard` : extras, épisode à reprendre d'une série, titre gardé hors ligne).
    pub(crate) fn of(cx: &App, item_id: &str) -> Self {
        Self {
            here: Here(arrival::take_left_picture()),
            ..Self::told(cx, item_id)
        }
    }

    fn told(cx: &App, item_id: &str) -> Self {
        if let Some(card) = arrival::received::<CardModel>(cx, item_id) {
            return Self::of_card(&card);
        }
        arrival::received::<FicheCard>(cx, item_id).map_or_else(Self::default, |card| Self::of_fiche_card(&card))
    }

    /// Une carte de la fiche ne porte pas le nom de la série : son nom, sa ligne d'épisode.
    fn of_fiche_card(card: &FicheCard) -> Self {
        let (title, subtitle) = titles(&card.kind, &card.name, None, card.episode_code.as_deref());
        Self {
            title: Some(title.into()),
            subtitle: subtitle.map(SharedString::from),
            image: card.image_url.clone(),
            here: Here::default(),
        }
    }

    /// Le titre et sa ligne comme le moteur les dira (`playback_titles` : un épisode prend le nom
    /// de sa série, sa ligne « S01E02 — Titre ») ; l'image : le décor 16:9 de la carte.
    fn of_card(card: &CardModel) -> Self {
        let item = &card.item;
        let (title, subtitle) = titles(
            &item.r#type,
            &item.name,
            item.series_name.as_deref(),
            card.episode_code.as_deref(),
        );
        Self {
            title: Some(title.into()),
            subtitle: subtitle.map(SharedString::from),
            image: card.banner_url.clone(),
            here: Here::default(),
        }
    }
}

/// `playback_titles` du moteur, d'après ce qu'une carte porte.
fn titles(kind: &str, name: &str, series: Option<&str>, code: Option<&str>) -> (String, Option<String>) {
    if kind != "Episode" {
        return (name.to_owned(), None);
    }
    let title = series.map_or_else(|| name.to_owned(), str::to_owned);
    (title, code.map(|code| format!("{code} — {name}")))
}

impl PlayerStage {
    /// L'écran de chargement et sa sortie : tant que la première image n'est pas là.
    pub(super) fn loading_layer(
        &self,
        view: &View,
        session: &Entity<WatchSession>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let title = {
            let session = session.read(cx);
            let watch = session.watch.as_ref().and_then(|watch| watch.as_ref().ok());
            watch.map(|watch| SharedString::from(watch.title.clone()))
        };
        let known = &self.arrived;
        let back = self.back_corner(window, cx);
        div()
            .absolute()
            .inset_0()
            .child(loading(
                Loading {
                    size: view.size,
                    poster: Backdrop {
                        carried: self.carried(cx),
                        ..self.film.backdrop.clone()
                    },
                    title: title.or_else(|| known.title.clone()),
                    subtitle: self.film.heading.subtitle.clone().or_else(|| known.subtitle.clone()),
                    ribbon: self.film.ribbon.clone(),
                    night: self.night(window),
                },
                window,
            ))
            .child(back)
    }

    /// Le retour, posé à sa place : l'attente et les pannes l'ont au même endroit que le lecteur.
    pub(super) fn back_corner(&self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        div()
            .absolute()
            .left(HEAD_INLINE)
            .top(head_top(window))
            .child(back(window, cx).on_click(cx.listener(|stage, _, _, cx| stage.leave(cx))))
    }
}

#[cfg(test)]
mod tests {
    use super::titles;

    #[test]
    fn an_episode_takes_its_series_name_and_its_code_line() {
        assert_eq!(
            titles("Episode", "Le pilote", Some("Ma série"), Some("S01E01")),
            ("Ma série".to_owned(), Some("S01E01 — Le pilote".to_owned()))
        );
        assert_eq!(titles("Movie", "Nosferatu", None, None), ("Nosferatu".to_owned(), None));
        // Un épisode sans série connue garde son propre nom.
        assert_eq!(titles("Episode", "Seul", None, None), ("Seul".to_owned(), None));
    }
}
