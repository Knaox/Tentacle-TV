//! UN CLIC SUR LA CARTE du dessus ouvre sa page (12/12, demande de Damien) : la FICHE d'un titre de
//! la bibliothèque (`jellyfinItemId`), par le vol de l'affiche (`cards::set_detail_origin`, comme
//! une carte de rangée) ; sinon la page du titre que l'extension qui tient les titres déclare
//! (`TitleState.page`, contrat `titles` résolu par le moteur — aucune extension n'est nommée ici),
//! la carte grandissant jusqu'à la page (`cards::opening` du kit). Sans page déclarée (aucune extension, ou
//! éteinte), le clic ne fait rien.
//!
//! La modale se MASQUE sans quitter la séance (`WtAffinityIntent::Hide`) : chez les autres, rien ne
//! change, et l'entrée du panneau ou de la salle rouvre la pile là où elle en était.
use std::collections::{HashMap, HashSet};

use gpui::{Context, Window};
use serde_json::Value;
use tentacle_client::{ExtensionsAnswer, ExtensionsIntent, RemoteAnswer, RemoteIntent, WtAffinityIntent};
use tentacle_gpui_kit::{cards, engine, i18n, route};

use super::Affinity;
use super::card::RADIUS;

/// Les pages des titres hors bibliothèque : `Some(adresse)`, `None` (aucune page), ou pas encore
/// demandées. Une fois par titre.
#[derive(Default)]
pub(super) struct Pages {
    known: HashMap<String, Option<String>>,
    asked: HashSet<String>,
}

fn text(card: &Value, key: &str) -> Option<String> {
    card.get(key)
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

/// Les pages de ces titres (« movie:603 »), demandées au moteur ; vide : aucune extension n'en dit.
async fn pages_of(client: tentacle_client::Client, keys: Vec<String>) -> HashMap<String, Option<String>> {
    let intent = RemoteIntent::TitleStates {
        keys: keys.clone(),
        lang: i18n::current_lang().code().to_owned(),
    };
    let states = match client.ask(ExtensionsIntent::Remote(intent)).await {
        Ok(ExtensionsAnswer::Remote(RemoteAnswer::TitleStates(states))) => states,
        _ => Default::default(),
    };
    keys.into_iter()
        .map(|key| {
            let href = states
                .get(&key)
                .and_then(|state| state.page.as_ref())
                .map(|page| page.href.clone());
            (key, href)
        })
        .collect()
}

impl Affinity {
    /// Demande d'AVANCE la page des titres hors bibliothèque de la carte du dessus et de la suivante :
    /// au clic, la page est déjà connue.
    pub(super) fn want_pages(&mut self, cx: &mut Context<Self>) {
        let Some(view) = self.view.as_ref() else { return };
        let keys: Vec<String> = view
            .deck
            .cards
            .iter()
            .take(2)
            .filter(|card| text(card, "jellyfinItemId").is_none())
            .filter_map(|card| text(card, "key"))
            .filter(|key| self.pages.asked.insert(key.clone()))
            .collect();
        if keys.is_empty() || !engine::is_installed(cx) {
            return;
        }
        let client = engine::client(cx);
        cx.spawn(async move |affinity, cx| {
            let found = pages_of(client, keys).await;
            let _ = affinity.update(cx, |affinity, _| affinity.pages.known.extend(found));
        })
        .detach();
    }

    /// Le clic sur la carte du dessus.
    pub(super) fn open_top(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(card) = self.view.as_ref().and_then(|view| view.deck.cards.first()).cloned() else {
            return;
        };
        let place = self.top_place.get();
        let poster = text(&card, "posterUrl");
        if let Some(item_id) = text(&card, "jellyfinItemId") {
            // La fiche s'ouvre depuis la carte : le vol de l'affiche, comme d'une rangée.
            if let Some(bounds) = place {
                cards::set_detail_origin(cx, item_id.clone(), bounds, poster);
            }
            self.hide(cx);
            route::navigate(format!("/media/{item_id}").as_str(), cx);
            return;
        }
        let Some(key) = text(&card, "key") else { return };
        match self.pages.known.get(&key).cloned() {
            Some(Some(href)) => self.open_page(href, place, poster, window, cx),
            Some(None) => {}
            // Pas encore connue : demandée maintenant, ouverte à la réponse si elle existe.
            None => {
                if !engine::is_installed(cx) {
                    return;
                }
                self.pages.asked.insert(key.clone());
                let client = engine::client(cx);
                let handle = window.window_handle();
                cx.spawn(async move |affinity, cx| {
                    let found = pages_of(client, vec![key.clone()]).await;
                    let href = found.get(&key).cloned().flatten();
                    let _ = handle.update(cx, |_, window, cx| {
                        let _ = affinity.update(cx, |affinity, cx| {
                            affinity.pages.known.extend(found);
                            if let Some(href) = href {
                                affinity.open_page(href, place, poster, window, cx);
                            }
                        });
                    });
                })
                .detach();
            }
        }
    }

    /// La page de l'extension, la carte grandissant de sa place jusqu'à la page.
    fn open_page(
        &mut self,
        href: String,
        place: Option<gpui::Bounds<gpui::Pixels>>,
        poster: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(from) = place {
            cards::opening::start((from, RADIUS), poster, true, window, cx);
        }
        self.hide(cx);
        route::navigate(href.as_str(), cx);
    }

    /// Masque la modale TOUT DE SUITE (rien ne reste par-dessus la page qui s'ouvre), puis le dit au
    /// moteur, qui garde la séance.
    fn hide(&mut self, cx: &mut Context<Self>) {
        if let Some(view) = self.view.as_mut() {
            view.open = false;
        }
        cx.notify();
        self.ask(WtAffinityIntent::Hide, cx);
    }
}
