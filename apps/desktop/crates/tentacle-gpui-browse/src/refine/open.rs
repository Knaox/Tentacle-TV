//! UN CLIC SUR LA CARTE du dessus d'« Affiner » ouvre sa page (12/12, demande de Damien) : la FICHE
//! d'un titre de la bibliothèque (`jellyfinItemId`), par le vol de l'affiche (`cards::set_detail_origin`,
//! comme une carte de rangée) ; sinon la page du titre que l'extension qui tient les titres déclare
//! (`TitleState.page`, la mémoire partagée des titres — aucune extension n'est nommée ici), la carte
//! grandissant jusqu'à la page (`cards::opening` du kit). Sans page déclarée (aucune extension, ou
//! éteinte), le clic ne fait rien. Un clic est un appui relâché sans avoir glissé (`drag.rs`) ; ⓘ et
//! Espace gardent le synopsis.
use gpui::{Context, Div, MouseButton, MouseDownEvent, Window, canvas, prelude::*};
use serde_json::Value;
use tentacle_gpui_kit::{cards, route};

use super::RefinePage;
use super::card::RADIUS;
use super::session::key_of;
use crate::titles::store;

fn text(card: &Value, key: &str) -> Option<String> {
    card.get(key)
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

impl RefinePage {
    /// La carte du dessus : sa place dans la fenêtre (le départ de l'ouverture), et l'appui qui la saisit.
    pub(super) fn grab(&self, top: Div, cx: &mut Context<Self>) -> Div {
        let place = self.top_place.clone();
        top.child(
            canvas(move |bounds, _, _| place.set(Some(bounds)), |_, _, _, _| {})
                .absolute()
                .size_full(),
        )
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|page, event: &MouseDownEvent, _, cx| page.drag_start(event, cx)),
        )
    }

    /// Demande d'AVANCE l'état des titres hors bibliothèque des deux cartes du dessus : au clic, leur
    /// page est déjà connue.
    pub(super) fn want_pages(&mut self, cx: &mut Context<Self>) {
        let keys: Vec<String> = self
            .deck
            .queue
            .iter()
            .take(2)
            .filter(|card| text(card, "jellyfinItemId").is_none())
            .map(key_of)
            .collect();
        if !keys.is_empty() {
            store::want(keys, cx);
        }
    }

    /// Le clic sur la carte du dessus.
    pub(super) fn open_top(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(card) = self.deck.queue.first() else { return };
        let (place, poster) = (self.top_place.get(), text(card, "posterUrl"));
        if let Some(item_id) = text(card, "jellyfinItemId") {
            if let Some(bounds) = place {
                cards::set_detail_origin(cx, item_id.clone(), bounds, poster);
            }
            route::navigate(format!("/media/{item_id}").as_str(), cx);
            return;
        }
        let key = key_of(card);
        let href = store::state(&key, cx)
            .and_then(|state| state.page.as_ref())
            .map(|page| page.href.clone());
        let Some(href) = href else { return };
        if let Some(from) = place {
            cards::opening::start((from, RADIUS), poster, false, window, cx);
        }
        route::navigate(href.as_str(), cx);
    }
}
