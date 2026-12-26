//! « COMBIEN DE TEMPS AVEZ-VOUS ? » : on règle le temps de sa soirée, et seuls les titres qui tiennent dedans
//! restent allumés — un film entier, ce qui reste d'un film commencé, l'épisode suivant d'une série.
//!
//! Tout se calcule ici, avec des cartes que l'app a déjà ou sait demander : les reprises et les épisodes
//! suivants de l'accueil (le même cache), les recommandations de la page, Ma liste ; et, s'il n'y a pas là de
//! quoi choisir, les films non vus les mieux notés de la bibliothèque. Rien n'est demandé de plus à notre
//! serveur, rien n'est envoyé. Le temps choisi reste sur l'appareil.
//!
//! Au bout de la glissière (« 3 h 50 et plus », `scale`), tout tient : les plus longs films pas encore vus se
//! demandent à ce moment-là, et s'ajoutent.
mod pick;
mod scale;
mod view;
mod wall;

use std::collections::HashMap;
use std::time::Duration;

use gpui::{App, Context, Task};
use tentacle_client::{
    CardModel, CardsAnswerRemote, CardsIntentRemote, Client, HomeRowKind, LibraryAnswer, LibraryBrowseState,
    LibraryIntent, Refused, UserList,
};
use tentacle_gpui_kit::cards::Tween;
use tentacle_gpui_kit::engine::{QueryKey, Resource};
use tentacle_gpui_kit::{device, session};

use crate::ask::{self, ROW_IMAGES};
use crate::home::row_key;
use pick::{Pick, Source, arranged, pick_of, with_long};

/// Le temps choisi, en minutes, gardé sur l'appareil.
const STORAGE_KEY: &str = "tentacle_reco_time_budget";
/// Une heure quarante : un film ordinaire.
const USUAL: f32 = 100.0;
const FRESH: Duration = Duration::from_secs(60);
/// En deçà, la bibliothèque complète.
const ENOUGH: usize = 14;
/// À partir de là, les plus longs films se demandent.
const NEAR_THE_END: f32 = 165.0;
/// Les titres montrés au plus.
const MOST: usize = 36;

type Cards = Vec<CardModel>;

pub(super) struct TimeBudget {
    resume: Resource<Cards>,
    next_up: Resource<Cards>,
    watchlist: Resource<Cards>,
    /// Les films de la bibliothèque : demandés seulement si le reste ne suffit pas.
    library: Option<Resource<Cards>>,
    /// Les plus longs, demandés quand la main approche du bout.
    long: Option<Resource<Cards>>,
    /// Les titres des rangées de la page.
    suggested: Vec<Pick>,
    /// Ce qui se montre, et ce dont c'est tiré (rien ne se recalcule pendant qu'on règle le temps).
    picks: Vec<Pick>,
    counted: [usize; 6],
    minutes: f32,
    /// La lumière de chaque affiche.
    lit: HashMap<String, Tween>,
    /// La première rangée montrée : elle suit le temps.
    row: Option<Tween>,
    /// L'heure de fin avance avec l'horloge.
    clock: Option<Task<()>>,
    _session: gpui::Subscription,
}

async fn row(client: Client, kind: HomeRowKind) -> Result<Cards, Refused> {
    ask::home_row_cards(client, kind, None).await
}

async fn listed(client: Client) -> Result<Cards, Refused> {
    let intent = CardsIntentRemote::UserListCards {
        list: UserList::Watchlist,
        image_sizes: Some(ROW_IMAGES),
    };
    match client.ask(LibraryIntent::RemoteCards(intent)).await? {
        LibraryAnswer::RemoteCards(CardsAnswerRemote::UserListCards(cards)) => Ok(cards),
        _ => Err(Refused::internal()),
    }
}

/// Les films pas encore vus, `by` d'abord (Jellyfin trie) : une page par bibliothèque de films, deux au plus.
async fn unseen(client: Client, by: &str) -> Result<Cards, Refused> {
    let libraries = ask::libraries(client.clone()).await?;
    let state = LibraryBrowseState {
        status_filter: Some("IsUnplayed".to_owned()),
        sort_by: by.to_owned(),
        sort_order: "Descending".to_owned(),
        ..LibraryBrowseState::default()
    };
    let mut cards = Vec::new();
    let films = libraries
        .into_iter()
        .filter(|library| library.view.collection_type.as_deref() == Some("movies"));
    for library in films.take(2) {
        // Une bibliothèque en panne n'éteint pas l'autre.
        if let Ok(page) = ask::library_page_cards(client.clone(), library.view.id, state.clone(), 0).await {
            cards.extend(page.cards);
        }
    }
    Ok(cards)
}

impl TimeBudget {
    pub(super) fn new(cx: &mut Context<Self>) -> Self {
        let kept = device::get(STORAGE_KEY, cx).and_then(|kept| kept.parse::<f32>().ok());
        Self {
            resume: Resource::cached(
                cx,
                row_key("resume").read_as("reco.time.row"),
                FRESH,
                |time: &mut Self| &mut time.resume,
                |client| row(client, HomeRowKind::Resume),
            ),
            next_up: Resource::cached(
                cx,
                row_key("nextUp").read_as("reco.time.row"),
                FRESH,
                |time: &mut Self| &mut time.next_up,
                |client| row(client, HomeRowKind::NextUp),
            ),
            watchlist: Resource::cached(
                cx,
                QueryKey::new("reco.time.watchlist", &()),
                FRESH,
                |time: &mut Self| &mut time.watchlist,
                listed,
            ),
            library: None,
            suggested: Vec::new(),
            picks: Vec::new(),
            counted: [usize::MAX; 6],
            long: None,
            minutes: scale::minutes_at(scale::stop_of(kept.unwrap_or(USUAL))) as f32,
            lit: HashMap::new(),
            row: None,
            clock: None,
            _session: session::observe(cx, |time: &mut Self, cx| *time = Self::new(cx)),
        }
    }

    /// Les cartes des rangées de la page viennent d'arriver.
    pub(super) fn suggest(&mut self, cards: &[CardModel], cx: &mut Context<Self>) {
        self.suggested
            .extend(cards.iter().filter_map(|card| pick_of(card, Source::Reco)));
        cx.notify();
    }

    fn waiting(&self) -> bool {
        self.resume.is_loading() || self.next_up.is_loading() || self.watchlist.is_loading()
    }

    /// Les titres à montrer, refaits quand une source a parlé.
    fn sync(&mut self, cx: &mut Context<Self>) {
        let count = |cards: &Resource<Cards>| cards.get().map_or(usize::MAX, Vec::len);
        let counted = [
            count(&self.resume),
            count(&self.next_up),
            self.suggested.len(),
            count(&self.watchlist),
            self.library.as_ref().map_or(usize::MAX, count),
            self.long.as_ref().map_or(usize::MAX, count),
        ];
        self.want_long(cx);
        if self.counted == counted {
            return;
        }
        self.counted = counted;
        let of = |cards: Option<&Cards>, source: Source| -> Vec<Pick> {
            cards
                .into_iter()
                .flatten()
                .filter_map(|card| pick_of(card, source))
                .collect()
        };
        let mut picks = of(self.resume.get(), Source::Resume);
        picks.extend(of(self.next_up.get(), Source::NextUp));
        picks.extend(self.suggested.iter().cloned());
        picks.extend(of(self.watchlist.get(), Source::Watchlist));
        picks.extend(of(self.library.as_ref().and_then(Resource::get), Source::Library));
        // Un film fleuve n'est jamais de ceux qui cèdent la place : au bout de la glissière, il est là.
        let mut long = picks.clone();
        long.extend(of(self.long.as_ref().and_then(Resource::get), Source::Library));
        self.picks = with_long(arranged(picks, MOST), long);
        if self.library.is_none() && !self.waiting() && self.picks.len() < ENOUGH {
            self.library = Some(Resource::cached(
                cx,
                QueryKey::new("reco.time.library", &()),
                FRESH,
                |time: &mut Self| time.library.get_or_insert_with(Resource::idle),
                |client| unseen(client, "CommunityRating"),
            ));
        }
    }

    /// Les plus longs films, un peu avant le bout : ils y sont quand la main arrive.
    fn want_long(&mut self, cx: &mut Context<Self>) {
        if self.long.is_none() && self.minutes >= NEAR_THE_END {
            self.long = Some(Resource::cached(
                cx,
                QueryKey::new("reco.time.long", &()),
                FRESH,
                |time: &mut Self| time.long.get_or_insert_with(Resource::idle),
                |client| unseen(client, "Runtime"),
            ));
        }
    }

    /// La glissière : le temps change, les affiches s'allument ou s'éteignent.
    fn set(&mut self, minutes: f32, cx: &mut Context<Self>) {
        if (self.minutes - minutes).abs() > f32::EPSILON {
            self.minutes = minutes;
            cx.notify();
        }
    }

    /// Le temps choisi reste sur l'appareil.
    fn keep(&self, cx: &App) {
        device::set(STORAGE_KEY, &format!("{}", self.minutes as i64), cx);
    }

    /// L'heure de fin se relit à chaque minute, tant que la section est là.
    fn tick(&mut self, cx: &mut Context<Self>) {
        if self.clock.is_some() {
            return;
        }
        self.clock = Some(cx.spawn(async move |time, cx| {
            loop {
                let left = 60 - (view::now_seconds() % 60) as u64;
                cx.background_executor().timer(Duration::from_secs(left)).await;
                if time.update(cx, |_, cx| cx.notify()).is_err() {
                    break;
                }
            }
        }));
    }
}
