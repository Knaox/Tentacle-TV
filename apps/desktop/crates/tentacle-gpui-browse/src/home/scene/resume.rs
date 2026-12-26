//! LES REPRISES de la scène : les cartes de « Là où vous en étiez » (la même demande, le même cache, le
//! même miroir du lancement que la rangée d'avant), et le grand décor de celles que le bandeau ne montre
//! pas (le fond de la série pour un épisode), demandé en une fois.
//!
//! Rien ne bouge sous le curseur (`held_row_view`) : tant que la main est là (`keeping`), un titre qui quitte la
//! bande (« vu ») y reste, ce qui arrive attend.
use std::collections::HashMap;
use std::time::Duration;

use gpui::{Context, Subscription};
use tentacle_client::{
    CardModel, CardsAnswerRemote, CardsIntentRemote, Client, Event, HomeRowKind, LibraryAnswer, LibraryEvent,
    LibraryIntent, held_row_view,
};
use tentacle_gpui_kit::engine::{self, QueryKey, Resource};
use tentacle_gpui_kit::{images, session};

use crate::ask;
use crate::home::{mirror, row};

const FRESH: Duration = Duration::from_secs(30);
/// La clé de la rangée dans la mise en page.
const KEY: &str = "resume";

pub struct Resume {
    cards: Resource<Vec<CardModel>>,
    /// Le grand décor de chaque titre visé (`target`), et ceux déjà demandés.
    wide: HashMap<String, String>,
    asked: Vec<String>,
    /// Les logos demandés d'avance : la scène passe d'une reprise à l'autre, chacun est déjà là.
    logos: Vec<String>,
    /// La photographie de la bande, tant qu'elle est tenue.
    frozen: Option<Vec<CardModel>>,
    _subscriptions: [Subscription; 2],
}

/// Le titre dont le décor habille celui-ci : la série d'un épisode.
fn target(card: &CardModel) -> &str {
    let item = &card.item;
    match (item.r#type.as_str(), &item.series_id) {
        ("Episode", Some(series)) => series,
        _ => &item.id,
    }
}

fn wide_key() -> QueryKey {
    QueryKey::new("home.wide", &())
}

async fn read(client: Client) -> Result<Vec<CardModel>, tentacle_client::Refused> {
    ask::home_row_cards(client, HomeRowKind::Resume, None).await
}

impl Resume {
    pub fn new(cx: &mut Context<Self>) -> Self {
        // Les grands décors déjà lus : un retour à l'accueil ne les redemande pas, et ne passe plus par la
        // vignette le temps d'un aller-retour.
        let wide: HashMap<String, String> = engine::recall(&wide_key()).unwrap_or_default();
        Self {
            cards: Resource::mirrored(
                cx,
                row::cache_key(KEY).read_as("home.row.resume"),
                mirror::row(KEY),
                FRESH,
                |resume: &mut Self| &mut resume.cards,
                read,
            ),
            asked: wide.keys().cloned().collect(),
            wide,
            logos: Vec::new(),
            frozen: None,
            _subscriptions: [
                engine::on_event(cx, |resume: &mut Self, event, cx| {
                    let Event::Library(LibraryEvent::HomeUpdate { query_keys, .. }) = event else {
                        return;
                    };
                    if HomeRowKind::Resume.refreshed_by(query_keys) {
                        // La relecture ne réécrit pas le cache : la réponse d'avant n'y vaut plus rien.
                        engine::invalidate(cx, &row::cache_key(KEY));
                        resume.reload(cx);
                    }
                }),
                session::observe(cx, |resume: &mut Self, cx| {
                    resume.frozen = None;
                    resume.reload(cx);
                }),
            ],
        }
    }

    fn reload(&mut self, cx: &mut Context<Self>) {
        self.asked.retain(|id| self.wide.contains_key(id));
        self.cards.reload(cx, |resume| &mut resume.cards, read);
    }

    /// La première lecture n'a pas encore répondu.
    pub fn loading(&self) -> bool {
        self.cards.is_loading()
    }

    /// Les reprises à montrer. Une lecture qui a échoué n'en a pas : la scène montre le bandeau.
    pub fn cards(&self) -> Vec<CardModel> {
        let latest = self.cards.get().map_or(&[][..], Vec::as_slice);
        let last_seen = latest.iter().map(|card| (card.key.clone(), card.clone())).collect();
        held_row_view(
            latest,
            self.frozen.as_deref(),
            self.frozen.is_some(),
            |card| card.key.clone(),
            &last_seen,
        )
    }

    /// La bande tenue : la photographie ; lâchée, elle suit ses données.
    pub fn hold(&mut self, held: bool, cx: &mut Context<Self>) {
        if held != self.frozen.is_some() {
            self.frozen = held.then(|| self.cards());
            cx.notify();
        }
    }

    pub fn wide(&self, card: &CardModel) -> Option<String> {
        self.wide.get(target(card)).cloned()
    }

    /// Demande le grand décor des reprises que `covered` ne couvre pas, une seule fois par titre.
    pub fn want_wide(&mut self, covered: impl Fn(&str) -> bool, cx: &mut Context<Self>) {
        let cards = self.cards.get().map_or(&[][..], Vec::as_slice);
        for logo in cards.iter().filter_map(|card| card.logo_url.as_ref()) {
            if !self.logos.contains(logo) {
                self.logos.push(logo.clone());
                images::fetch_ahead(logo.clone(), cx);
            }
        }
        let mut ids: Vec<String> = Vec::new();
        for card in cards.iter().filter(|card| !covered(&card.item.id)) {
            let id = target(card).to_owned();
            if !self.asked.contains(&id) && !ids.contains(&id) {
                ids.push(id);
            }
        }
        if ids.is_empty() {
            return;
        }
        self.asked.extend(ids.iter().cloned());
        let client = engine::client(cx);
        cx.spawn(async move |resume, cx| {
            let intent = CardsIntentRemote::CardsByIds {
                ids,
                image_sizes: Some(ask::PAGE_IMAGES),
            };
            let answer = client.ask(LibraryIntent::RemoteCards(intent)).await;
            // Une panne : la vignette sert de décor ; la prochaine relecture redemandera.
            let Ok(LibraryAnswer::RemoteCards(CardsAnswerRemote::CardsByIds(cards))) = answer else {
                return;
            };
            let _ = resume.update(cx, |resume, cx| {
                let found = cards
                    .into_iter()
                    .filter_map(|card| Some((card.item.id.clone(), card.banner_url?)));
                resume.wide.extend(found);
                engine::keep(&wide_key(), resume.wide.clone());
                cx.notify();
            });
        })
        .detach();
    }
}
