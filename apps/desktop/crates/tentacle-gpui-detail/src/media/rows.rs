//! LES RANGÉES DE TITRES de la fiche — « Contenu de la collection », « Fait partie de », « Titres similaires »
//! (`MediaRow` du web) : la rangée et les cartes du kit (`kit::rail`, `kit::cards`), nourries par le
//! modèle de carte du moteur. Une rangée vide ne se montre pas.
use gpui::{Context, Entity, prelude::*};
use tentacle_client::{CardModel, FicheView};
use tentacle_gpui_kit::cards::CardShape;
use tentacle_gpui_kit::engine::{QueryKey, Resource};
use tentacle_gpui_kit::i18n;
use tentacle_gpui_kit::rail::Rail;

use super::MediaPage;

// La saga d'un film : son état vit avec les rangées.
#[path = "saga.rs"]
pub(crate) mod saga;
use crate::ask::{self, Related};

/// Une rangée : ses cartes demandées, son rail (né avec la demande), et si le rail les a reçues.
pub struct Row {
    cards: Resource<Vec<CardModel>>,
    rail: Option<Entity<Rail>>,
    synced: bool,
}

impl Default for Row {
    fn default() -> Self {
        Self {
            cards: Resource::idle(),
            rail: None,
            synced: false,
        }
    }
}

#[derive(Default)]
pub struct RowsState {
    asked_for: Option<String>,
    pub collection: Row,
    /// « Fait partie de » (`IncludedInRow`) : tout titre sauf une collection.
    pub included_in: Row,
    pub similar: Row,
    /// La saga d'un film (`saga.rs`).
    pub saga: saga::SagaState,
    /// La rangée « Extras » (`extras.rs`).
    pub extras: super::extras::ExtrasState,
}

impl Row {
    fn ask(
        &mut self,
        key: &'static str,
        title: String,
        field: fn(&mut MediaPage) -> &mut Resource<Vec<CardModel>>,
        related: Related,
        cx: &mut Context<MediaPage>,
    ) {
        self.rail = Some(cx.new(|cx| Rail::new(key, title, CardShape::Poster, cx)));
        let asked = QueryKey::new("detail.related", &related);
        let asked = match related {
            Related::Similar { .. } => asked.read_as("detail.similar"),
            _ => asked,
        };
        // Les proches d'un titre ne bougent guère ; ce que contient une collection, si.
        let fresh = match related {
            Related::Similar { .. } => super::STEADY,
            _ => super::FRESH,
        };
        self.cards = Resource::cached(cx, asked, fresh, field, move |client| {
            ask::related_cards(client, related)
        });
        self.synced = false;
    }

    /// Les cartes arrivées passent au rail, une fois.
    fn sync(&mut self, cx: &mut Context<MediaPage>) {
        if self.synced {
            return;
        }
        if let (Some(cards), Some(rail)) = (self.cards.get(), &self.rail) {
            self.synced = true;
            let cards = cards.clone();
            rail.update(cx, |rail, cx| rail.set_cards(cards, cx));
        }
    }

    /// Le rail, s'il a de quoi montrer.
    pub fn shown(&self, cx: &Context<MediaPage>) -> Option<Entity<Rail>> {
        // Passée hors ligne, la page ne montre plus les rangées du serveur (leurs titres n'y sont pas).
        let rail = self
            .rail
            .as_ref()
            .filter(|_| self.synced && !super::state::offline(cx))?;
        (!rail.read(cx).is_empty()).then(|| rail.clone())
    }

    /// Le nombre de ses titres, une fois connus.
    pub fn count(&self) -> Option<usize> {
        self.cards.get().map(Vec::len)
    }
}

impl MediaPage {
    /// Les rangées de la fiche, demandées UNE fois par titre, puis remises à leur rail.
    pub(crate) fn ensure_rows(&mut self, view: &FicheView, cx: &mut Context<Self>) {
        // Hors ligne : ni extras, ni saga, ni « Fait partie de », ni similaires (le serveur seul les sait).
        if super::state::offline(cx) {
            return;
        }
        self.ensure_extras(view, cx);
        self.ensure_saga(view, cx);
        if self.rows.asked_for.as_deref() != Some(view.id.as_str()) {
            self.rows.asked_for = Some(view.id.clone());
            if view.kind == "BoxSet" {
                let related = Related::Collection {
                    box_set_id: view.id.clone(),
                };
                let title = i18n::tr("common:collectionContent");
                self.rows.collection.ask(
                    "detail-collection",
                    title,
                    |page| &mut page.rows.collection.cards,
                    related,
                    cx,
                );
            } else {
                self.rows.included_in.ask(
                    "detail-included-in",
                    i18n::tr("media:detailIncludedIn"),
                    |page| &mut page.rows.included_in.cards,
                    Related::IncludedIn {
                        item_id: view.id.clone(),
                    },
                    cx,
                );
            }
            // Un épisode montre les titres proches de sa SÉRIE.
            let item_id = match (view.kind.as_str(), &view.series_id) {
                ("Episode", Some(series_id)) => series_id.clone(),
                _ => view.id.clone(),
            };
            let title = i18n::tr("mueDetail:sameWaters");
            self.rows.similar.ask(
                "detail-similar",
                title,
                |page| &mut page.rows.similar.cards,
                Related::Similar { item_id },
                cx,
            );
        }
        self.rows.collection.sync(cx);
        self.rows.included_in.sync(cx);
        self.rows.similar.sync(cx);
        self.sync_saga(cx);
    }
}
