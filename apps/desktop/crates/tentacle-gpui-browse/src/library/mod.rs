//! UNE BIBLIOTHÈQUE (`/library/:libraryId`) — `pages/Library.tsx` du web : sa bannière (le fond
//! d'un de ses titres, son nom, ses nombres), sa barre d'outils (recherche, tri, filtres), puis
//! sa grille d'affiches, fenêtrée, qui se complète en défilant. Tout vient du moteur : l'état de
//! la barre (`browse.apply`), les pages de cartes (`browseCards`), les nombres, les genres.
pub(crate) mod banner;
pub mod bar;
mod deletion_host;
mod empty;
mod glow;
pub(crate) mod grid;
mod load;
mod memory;
mod prepare;

use std::time::Duration;

use gpui::{AnyElement, Context, Entity, IntoElement, Render, Subscription, Window, div, prelude::*, px};
use tentacle_client::{CardModel, LibraryBrowseState, LibraryEntry, LibraryFacet};
use tentacle_gpui_kit::cards::TitleCard;
use tentacle_gpui_kit::carry::pane::Pane;
use tentacle_gpui_kit::engine::{Loadable, Resource};
use tentacle_gpui_kit::{carry, comeback, components, i18n, page, rail, session, theme};

use crate::ask;
use crate::deletion::DeletionOps;
use banner::{BannerText, banner_height, catalog_banner};
use bar::{BarOptions, BrowseBar, BrowseBarChanged};
pub(crate) use prepare::prepare;

/// La fraîcheur des données d'en-tête (noms, nombres, genres).
const FRESH: Duration = Duration::from_secs(60);
/// Le tirage de la bannière tient une heure.
const BANNER_FRESH: Duration = Duration::from_secs(60 * 60);
/// Où la barre se garde pour le retour (`comeback`).
const KEPT: &str = "library.bar";
/// La marge de la grille (`md:px-8`).
const GRID_GUTTER: f32 = 32.0;

pub struct LibraryPage {
    id: String,
    libraries: Resource<Vec<LibraryEntry>>,
    counts: Resource<Option<[u32; 4]>>,
    genres: Resource<Vec<LibraryFacet>>,
    /// Le titre tiré au sort pour la bannière (REC-2) : son fond ne suit pas les filtres (REC-32c).
    banner: Resource<Option<CardModel>>,
    /// Sa lueur de raccord (`glow.rs`), calculée une fois par source et par taille.
    glow: tentacle_gpui_kit::paint::glow::GlowCache,
    /// L'état de la barre (recherche, tri, filtres), tel que la barre l'a émis.
    state: LibraryBrowseState,
    /// L'état de la barre dont la grille MONTRÉE est la réponse.
    shown_state: LibraryBrowseState,
    platforms: Vec<tentacle_client::PlatformOption>,
    /// Le compte dont la grille montrée est la bibliothèque.
    account: Option<String>,
    /// La barre d'outils (`bar::BrowseBar`) : c'est elle qui fait avancer l'état par le moteur.
    bar: Entity<BrowseBar>,
    /// Où en est la première page de l'état courant.
    first: Loadable<()>,
    cards: Vec<Entity<TitleCard>>,
    /// Le début de la page suivante ; `None` : la grille est entière.
    next: Option<i64>,
    total: i64,
    loading_more: bool,
    /// Chaque changement d'état en ouvre une nouvelle : une réponse d'avant ne vaut plus.
    generation: u64,
    pane: Pane,
    /// Supprimer des titres : le mode sélection (`deletion`).
    deletion: crate::deletion::Deletion,
    /// Ce que les extensions trouvent hors bibliothèque pour la recherche en cours (`LibraryExternalResults`).
    external: Entity<crate::search::external::ExternalResults>,
    _bar: Subscription,
    _session: Subscription,
}

/// Ce qui précède la grille : la bannière (moins son recouvrement), la barre d'outils et sa marge.
fn above_grid(window: &Window) -> f32 {
    f32::from(banner_height(window)) - 56.0 + 135.0 + 24.0
}

impl LibraryPage {
    pub fn new(id: String, query: String, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let bar = cx.new(|cx| BrowseBar::new(BarOptions::default(), window, cx));
        // La texture de la lueur quitte l'atlas avec la page ; sa grille se garde pour le retour.
        cx.on_release(|page: &mut Self, cx| {
            page.glow.release(cx);
            page.keep_grid(cx);
        })
        .detach();
        let kept = comeback::kept::<LibraryBrowseState>(KEPT, cx).filter(|_| query.is_empty());
        let (for_counts, for_genres, for_banner) = (id.clone(), id.clone(), id.clone());
        let deletion = crate::deletion::Deletion::new(Some(id.clone()), cx);
        let mut page = Self {
            libraries: Resource::cached(
                cx,
                prepare::libraries_key(),
                FRESH,
                |page: &mut Self| &mut page.libraries,
                ask::libraries,
            ),
            counts: Resource::cached(
                cx,
                prepare::key("library.counts", &id),
                FRESH,
                |page: &mut Self| &mut page.counts,
                move |client| ask::library_header_counts(client, for_counts),
            ),
            genres: Resource::cached(
                cx,
                prepare::key("library.genres", &id),
                FRESH,
                |page: &mut Self| &mut page.genres,
                move |client| ask::library_genres(client, for_genres),
            ),
            // Le tirage est gardé une heure (`BACKDROP_STALE_TIME`) : la bannière ne change pas à chaque visite.
            banner: Resource::cached(
                cx,
                prepare::key("library.banner", &id),
                BANNER_FRESH,
                |page: &mut Self| &mut page.banner,
                move |client| ask::library_banner(client, for_banner),
            ),
            state: LibraryBrowseState::default(),
            shown_state: LibraryBrowseState::default(),
            platforms: Vec::new(),
            account: None,
            _bar: cx.subscribe(&bar, |page: &mut Self, _, changed: &BrowseBarChanged, cx| {
                page.keep_grid(cx);
                page.state = changed.0.clone();
                comeback::keep(KEPT, page.state.clone(), cx);
                page.remount(cx);
                page.load_first(cx);
                page.index_deletable(cx);
            }),
            bar,
            first: Loadable::Loading,
            cards: Vec::new(),
            next: None,
            total: 0,
            loading_more: false,
            generation: 0,
            pane: Pane::vertical("library-scroll", &page::scroll(cx), Self::content, cx),
            glow: Default::default(),
            deletion,
            external: cx.new(crate::search::external::ExternalResults::new),
            // Le compte change (connexion, profil) : la grille se redemande.
            _session: session::observe(cx, |page, cx| page.load_first(cx)),
            id,
        };
        if !query.is_empty() {
            page.adopt_address(query, window, cx);
            return page;
        }
        // Revenu ici : la barre telle qu'on l'avait laissée.
        if let Some(state) = kept {
            page.bar.update(cx, |bar, cx| bar.set_state(state.clone(), window, cx));
            page.state = state;
        }
        page.remount(cx);
        page.load_first(cx);
        page
    }

    fn library(&self) -> Option<&LibraryEntry> {
        self.libraries.get()?.iter().find(|entry| entry.view.id == self.id)
    }

    /// La ligne de nombres de la bannière : « 22 titres · 17 non vus · 2 en cours · 1 favori ».
    fn facts(&self) -> Vec<String> {
        let count = |key: &str, count: i64| i18n::tr_with(key, &[("count", count.to_string())]);
        match self.counts.get().copied().flatten() {
            Some([total, unwatched, resuming, favorites]) => {
                let mut facts = vec![count("library:titles", i64::from(total))];
                for (key, number) in [
                    ("library:statUnwatched", unwatched),
                    ("library:statInProgress", resuming),
                    ("library:statFavorites", favorites),
                ] {
                    if number > 0 {
                        facts.push(count(key, i64::from(number)));
                    }
                }
                facts
            }
            None if matches!(self.first, Loadable::Ready(())) => vec![count("library:titles", self.total)],
            None => Vec::new(),
        }
    }
}

impl Render for LibraryPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let selection_bar = self.deletion.active.then(|| crate::deletion::selection_bar(self, cx));
        div()
            .relative()
            .size_full()
            .child(self.pane.element())
            .children(selection_bar)
    }
}

impl LibraryPage {
    /// Ce qui défile, porté d'un bloc (`carry::pane`).
    fn content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        // Une bibliothèque absente de la liste n'a pas de page (`Library.tsx`) : la musique, les
        // listes de lecture et les collections n'y sont jamais (D-15), une supprimée non plus.
        if self.libraries.get().is_some() && self.library().is_none() {
            return crate::not_found::not_found_body(window, cx);
        }
        let name = self.library().map(|entry| entry.view.name.clone()).unwrap_or_default();
        // L'invite du champ suit le nom de la bibliothèque et la langue ; la barre reçoit ce qu'elle
        // montre (genres, nombre).
        let invite = i18n::tr_with("common:searchInLibrary", &[("name", name.clone())]);
        let genres = self.genres.get().cloned().unwrap_or_default();
        let total = (self.total > 0 || matches!(self.first, Loadable::Ready(()))).then_some(self.total);
        self.bar.update(cx, |bar, cx| {
            bar.set_invite(invite, window, cx);
            bar.set_genres(genres, cx);
            bar.set_total(total, cx);
        });
        // La bannière montre le fond du premier titre qui en a un.
        // Le fond tiré au sort, jamais celui du premier titre filtré ; rien tant qu'il n'est pas tiré.
        let banner = self.banner.get().cloned().flatten();
        let featured = banner.as_ref().and_then(|card| card.banner_url.clone());
        let boxed = (f32::from(rail::page_width(window)), f32::from(banner_height(window)));
        let glow = glow::layer(
            &mut self.glow,
            banner.and_then(|card| card.banner_halo_url),
            boxed,
            window,
            cx,
        );
        let width = f32::from(rail::page_width(window)) - 2.0 * GRID_GUTTER;
        let columns = grid::columns(width, f32::from(tentacle_gpui_kit::page::width(window)));
        let card_width = grid::card_width(width, columns);
        let stride = grid::row_stride(card_width);
        for card in &self.cards {
            card.update(cx, |card, cx| card.set_width(px(card_width), cx));
        }
        // Le haut de l'écran dans le repère de la grille : la bannière (moins son recouvrement),
        // la barre d'outils et sa marge la précèdent.
        let grid_top = above_grid(window);
        let scrolled = f32::from(page::scroll_top(cx));
        let view = f32::from(window.viewport_size().height);
        let rows = grid::row_count(self.cards.len(), columns);
        let visible = grid::visible_rows(rows, scrolled - grid_top, view, stride);
        // La fin approche (deux rangées) : la page suivante part.
        if self.next.is_some() && visible.end + 2 >= rows && matches!(self.first, Loadable::Ready(())) {
            self.load_more(cx);
        }
        let body = match &self.first {
            Loadable::Loading => div()
                .flex()
                .gap(px(grid::GAP))
                .children((0..columns).map(|index| {
                    components::skeleton(
                        ("library-skeleton", index),
                        px(card_width),
                        px(card_width * 1.5),
                        theme::RADIUS_LG,
                    )
                }))
                .into_any_element(),
            Loadable::Failed(refused) => {
                components::error_state(i18n::tr("common:contentErrorTitle"), refused).into_any_element()
            }
            Loadable::Ready(()) if self.cards.is_empty() => self.empty(&name, cx),
            Loadable::Ready(()) if self.deletion.active => {
                crate::deletion::selectable_grid(self, &self.cards, columns, (card_width, stride), visible, cx)
                    .into_any_element()
            }
            Loadable::Ready(()) => {
                let placed = grid::placed_rows(rows, scrolled - grid_top, view, stride);
                grid::poster_grid(&self.cards, columns, stride, placed).into_any_element()
            }
        };
        let text = BannerText {
            kicker: i18n::tr("common:librariesTitle"),
            title: name,
            facts: self.facts(),
        };
        // « Sélectionner » paraît dans la barre une fois le droit connu (sans lui, rien).
        if self.deletion.allowed() && !self.deletion.slot_set {
            self.deletion.slot_set = true;
            let slot = deletion_host::select_slot(cx.entity().downgrade());
            self.bar.update(cx, |bar, cx| bar.set_actions(Some(slot), cx));
        }
        let selecting = self.deletion.active;
        // Sous la grille ENTIÈRE d'une recherche : ce que la bibliothèque n'a pas, du même type qu'elle.
        let whole = matches!(self.first, Loadable::Ready(())) && self.next.is_none() && !selecting;
        let beyond = whole.then(|| {
            let kind = match self.library().and_then(|entry| entry.view.collection_type.as_deref()) {
                Some("movies") => Some(tentacle_client::ExternalKind::Movie),
                Some("tvshows") => Some(tentacle_client::ExternalKind::Series),
                _ => None,
            };
            self.external
                .update(cx, |external, _| external.show(kind, Some(12), card_width));
            div().px(px(GRID_GUTTER)).pb(px(40.0)).child(self.external.clone())
        });
        div()
            // Sous les cases, les rangées se montent d'après le défilement.
            .children(selecting.then(carry::pin))
            .pb(px(if selecting { 112.0 } else { 80.0 }))
            .child(catalog_banner(&self.id, featured, text, glow, window))
            .child(
                div()
                    .relative()
                    .mt(px(-56.0))
                    .child(div().px(px(GRID_GUTTER)).mb(px(24.0)).child(self.bar.clone()))
                    .child(div().px(px(GRID_GUTTER)).child(body))
                    .children(beyond),
            )
            .into_any_element()
    }
}
