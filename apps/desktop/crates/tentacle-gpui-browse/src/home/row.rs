//! Une RANGÉE de l'accueil : sa description vient de la page (`HomeRowModel`), ses cartes du
//! moteur (`homeRowCards`), relues quand le moteur dit que la rangée a bougé (`homeUpdate` : un
//! titre repris, un ajout en direct). Vide, elle se tait.
use gpui::{Context, Entity, IntoElement, Render, Subscription, Window, div, prelude::*};
use tentacle_client::{
    CardModel, Client, Event, HomeRowKind, HomeRowModel, HomeRowShape, HomeRowSource, LibraryEvent, RecoPageView,
    Refused,
};
use tentacle_gpui_kit::cards::CardShape;
use tentacle_gpui_kit::engine::{self, Loadable, QueryKey, Resource};
use tentacle_gpui_kit::i18n;
use tentacle_gpui_kit::rail::{self, Rail, row_skeleton};

use crate::ask;

// Une rangée « Pour vous » de l'accueil : ses cartes du kit (`reco_shelf.rs`).
#[path = "reco_shelf.rs"]
mod reco_shelf;

/// La fraîcheur d'une rangée (le `staleTime` du web pour l'accueil).
const FRESH: std::time::Duration = std::time::Duration::from_secs(30);

/// La clé de cache des cartes d'une rangée (sa clé dans la mise en page).
pub(crate) fn cache_key(row: &str) -> QueryKey {
    QueryKey::new("home.row", &row.to_owned())
}

/// Sa ligne au tableau de fraîcheur du moteur : ce qui périme « Reprendre » ne périme pas les autres rangées.
fn view_of(kind: Option<HomeRowKind>) -> &'static str {
    match kind {
        Some(HomeRowKind::Resume) => "home.row.resume",
        Some(HomeRowKind::NextUp) => "home.row.nextUp",
        Some(HomeRowKind::Watched) => "home.row.watched",
        Some(HomeRowKind::Watchlist) => "home.row.watchlist",
        Some(HomeRowKind::Favorites) => "home.row.favorites",
        Some(HomeRowKind::Latest) => "home.row.latest",
        Some(HomeRowKind::Featured) | None => "home.row",
    }
}

fn kind_of(source: HomeRowSource) -> Option<HomeRowKind> {
    Some(match source {
        HomeRowSource::Resume => HomeRowKind::Resume,
        HomeRowSource::NextUp => HomeRowKind::NextUp,
        HomeRowSource::Watched => HomeRowKind::Watched,
        HomeRowSource::Watchlist => HomeRowKind::Watchlist,
        HomeRowSource::Favorites => HomeRowKind::Favorites,
        HomeRowSource::Latest => HomeRowKind::Latest,
        // Lue ailleurs : la page « Pour vous », ou l'extension elle-même.
        HomeRowSource::Reco | HomeRowSource::Extension => return None,
    })
}

fn title_of(row: &HomeRowModel) -> String {
    match (&row.title_key, &row.library) {
        (Some(key), Some(library)) => i18n::tr_with(key, &[("name", library.name.clone())]),
        (Some(key), None) => i18n::tr(key),
        _ => String::new(),
    }
}

/// Les vignettes de ces rangées ouvrent la fiche ; celles de « Prochains épisodes » lisent.
fn opens_details(row: &HomeRowModel) -> bool {
    matches!(row.source, HomeRowSource::Watchlist | HomeRowSource::Favorites)
}

fn shape_of(row: &HomeRowModel) -> CardShape {
    // Ma liste et Mes favoris se montrent en vignettes : une étagère à soi, pas un rayon.
    if opens_details(row) {
        return CardShape::Landscape;
    }
    match row.shape {
        HomeRowShape::Landscape | HomeRowShape::Episode => CardShape::Landscape,
        HomeRowShape::Poster => CardShape::Poster,
    }
}

pub struct HomeRow {
    model: HomeRowModel,
    kind: Option<HomeRowKind>,
    /// Combien de cartes elle montre au plus, si elle est de « Derniers ajouts » (`few::cards`).
    most: usize,
    rail: Entity<Rail>,
    cards: Resource<Vec<CardModel>>,
    /// Une rangée reco (`recoRow`) : la page « Pour vous », d'où elle tire ses titres.
    reco: Resource<RecoPageView>,
    _events: Subscription,
    /// Une rangée reco montre des titres absents : leur état redessine la rangée.
    _titles: crate::titles::store::Watch,
    /// Une rangée reco : les cartes du kit de ses titres de la bibliothèque.
    shelf: reco_shelf::RecoShelf,
}

type RowLibrary = Option<(String, Option<String>)>;

async fn cards_of(client: Client, kind: Option<HomeRowKind>, library: RowLibrary) -> Result<Vec<CardModel>, Refused> {
    match kind {
        Some(kind) => ask::home_row_cards(client, kind, library).await,
        // Une rangée « Pour vous » : ses cartes viennent de la page des recommandations.
        None => Ok(Vec::new()),
    }
}

impl HomeRow {
    pub fn new(model: HomeRowModel, most: usize, cx: &mut Context<Self>) -> Self {
        let kind = kind_of(model.source);
        let shape = shape_of(&model);
        let (key, title, see_all) = (model.key.clone(), title_of(&model), model.see_all.clone());
        let details = opens_details(&model);
        let rail = cx.new(|cx| {
            let rail = Rail::new(key, title, shape, cx).see_all(see_all);
            if details { rail.detail_click() } else { rail }
        });
        let library = Self::library_of(&model);
        // L-7 : au lancement, les cartes du dernier contenu connu d'un trait (miroir du moteur).
        let cards = Resource::mirrored(
            cx,
            cache_key(&model.key).read_as(view_of(kind)),
            super::mirror::row(&model.key),
            FRESH,
            |row: &mut Self| &mut row.cards,
            move |client| cards_of(client, kind, library),
        );
        // Une rangée reco lit la page « Pour vous » (une seule demande pour toutes, en cache).
        let reco = if model.reco_row.is_some() {
            let view = engine::once_known(cx, true, crate::reco::reco_view);
            Resource::cached(
                cx,
                crate::reco::page_key(),
                crate::reco::FRESH,
                |row: &mut Self| &mut row.reco,
                view,
            )
        } else {
            Resource::idle()
        };
        let mut row = Self {
            kind,
            most,
            rail,
            cards,
            reco,
            _titles: crate::titles::store::observe(cx),
            shelf: Default::default(),
            _events: engine::on_event(cx, |row: &mut Self, event, cx| {
                let Event::Library(LibraryEvent::HomeUpdate { query_keys, .. }) = event else {
                    return;
                };
                if row.kind.is_some_and(|kind| kind.refreshed_by(query_keys)) {
                    // La relecture ne réécrit pas le cache : la réponse d'avant n'y vaut plus rien. Sans
                    // cet oubli, un accueil remonté dans les 30 s la resservait sans relire — « Reprendre »
                    // revenait à l'état d'avant la lecture (retours du 06/12).
                    engine::invalidate(cx, &cache_key(&row.model.key));
                    row.reload(cx);
                }
            }),
            model,
        };
        row.sync(cx);
        row
    }

    /// Une bibliothèque de plus ou de moins change ce que chaque rangée montre.
    pub fn set_most(&mut self, most: usize, cx: &mut Context<Self>) {
        if self.most != most {
            self.most = most;
            cx.notify();
        }
    }

    fn library_of(model: &HomeRowModel) -> RowLibrary {
        model
            .library
            .as_ref()
            .map(|library| (library.id.clone(), library.collection_type.clone()))
    }

    fn reload(&mut self, cx: &mut Context<Self>) {
        let (kind, library) = (self.kind, Self::library_of(&self.model));
        self.cards
            .reload(cx, |row| &mut row.cards, move |client| cards_of(client, kind, library));
    }

    /// Les cartes connues passent au rail (une carte déjà là garde son entité) ; son titre suit
    /// la langue courante.
    fn sync(&mut self, cx: &mut Context<Self>) {
        let title = title_of(&self.model);
        let most = match self.model.source {
            HomeRowSource::Latest => self.most,
            _ => usize::MAX,
        };
        let cards = self.cards.get().map(|cards| cards.iter().take(most).cloned().collect());
        self.rail.update(cx, |rail, cx| {
            rail.set_title(title, cx);
            if let Some(cards) = cards {
                rail.set_cards(cards, cx);
            }
        });
    }
}

impl Render for HomeRow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Une rangée reco : celle de la page « Pour vous » qui porte son nom ; absente ou vide,
        // elle se tait.
        if let Some(name) = &self.model.reco_row {
            let found = self
                .reco
                .get()
                .and_then(|view| view.rows.iter().find(|row| &row.key == name))
                .filter(|row| !row.items.is_empty())
                .cloned();
            return match found {
                Some(row) => self.reco_shelf(&row, window, cx),
                None => div().into_any_element(),
            };
        }
        // Refaite parce que sa rangée bouge, elle n'a rien appris : ses titres sont déjà passés au rail.
        if window.told_anew() {
            self.sync(cx);
        }
        match self.cards.state() {
            Loadable::Loading => row_skeleton(
                &self.model.key,
                shape_of(&self.model),
                f32::from(rail::page_width(window)),
            )
            .into_any_element(),
            // Une rangée qui n'a pas pu se lire se tait : la page reste lisible (`RowErrorState`
            // du web ne paraît que pour une rangée attendue ; ici la page le dit pour toutes).
            Loadable::Failed(_) => div().into_any_element(),
            Loadable::Ready(cards) if cards.is_empty() && self.model.hide_when_empty => div().into_any_element(),
            Loadable::Ready(_) => {
                tentacle_gpui_kit::launch_clock::mark("accueil de Tentacle : cartes");
                self.rail.clone().into_any_element()
            }
        }
    }
}
