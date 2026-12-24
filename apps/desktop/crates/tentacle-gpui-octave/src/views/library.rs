//! La bibliothèque — `views/LibraryView.tsx` : albums, artistes, playlists, par onglets (des puces
//! `.octave-chip`). L'onglet vit dans l'adresse (`?tab=`, remplacé : pas d'entrée d'historique).
//! La grille de cartes se règle sur la largeur MESURÉE de son conteneur (`auto-fill`).

use std::time::Duration;

use gpui::{AnyElement, Context, Entity, IntoElement, Render, Window, canvas, div, prelude::*, px};
use tentacle_gpui_kit::carry::watch_below;
use tentacle_gpui_kit::engine::{Loadable, QueryKey, Refused, Resource};
use tentacle_gpui_kit::route::Route;
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{components, t};

use crate::components::cards::{CardItem, card_grid};
use crate::components::display;
use crate::components::hover::HoverTrack;
use crate::data::music;

const FRESH: Duration = Duration::from_secs(60);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Albums,
    Artists,
    Playlists,
}

impl Tab {
    fn of(route: &Route) -> Self {
        match route.query_value("tab") {
            Some("artists") => Self::Artists,
            Some("playlists") => Self::Playlists,
            _ => Self::Albums,
        }
    }

    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Albums => "albums",
            Self::Artists => "artists",
            Self::Playlists => "playlists",
        }
    }
}

pub struct LibraryView {
    tab: Tab,
    /// Le tri des albums (`tentacle_octave_album_sort`).
    sort: &'static str,
    items: Resource<Page>,
    /// Les pages suivantes, chargées à l'approche du bas (`LoadMore`), et le curseur de la suivante.
    more: Vec<CardItem>,
    cursor: Option<String>,
    /// Une page suivante a été chargée : le curseur vient d'elle, plus de la première.
    loaded_more: bool,
    fetching: bool,
    width: f32,
    hover: HoverTrack,
}

/// Une page : ses cartes et le curseur de la suivante (`None` : la dernière).
type Page = (Vec<CardItem>, Option<String>);

async fn load(
    client: tentacle_client::Client,
    tab: Tab,
    sort: &'static str,
    cursor: Option<String>,
) -> Result<Page, Refused> {
    let page = match tab {
        Tab::Albums => music::albums(client, cursor, sort)
            .await
            .map(|(albums, next)| (albums.into_iter().map(CardItem::Album).collect(), next)),
        Tab::Artists => music::artists(client, cursor)
            .await
            .map(|(artists, next)| (artists.into_iter().map(CardItem::Artist).collect(), next)),
        Tab::Playlists => music::playlists(client)
            .await
            .map(|playlists| (playlists.into_iter().map(CardItem::Playlist).collect(), None)),
    };
    page.map_err(Refused::new)
}

impl LibraryView {
    /// « Réessayer » : redemande, en gardant l'échec affiché jusqu'à la réponse (`refetch`).
    fn retry(&mut self, cx: &mut Context<Self>) {
        let (tab, sort) = (self.tab, self.sort);
        self.items
            .reload(cx, |view| &mut view.items, move |client| load(client, tab, sort, None));
    }

    pub fn new(route: &Route, cx: &mut Context<Self>) -> Self {
        let tab = Tab::of(route);
        let sort = super::library_chrome::sort(cx);
        Self {
            tab,
            sort,
            items: Self::items(tab, sort, cx),
            more: Vec::new(),
            cursor: None,
            loaded_more: false,
            fetching: false,
            width: 0.0,
            hover: HoverTrack::default(),
        }
    }

    fn items(tab: Tab, sort: &'static str, cx: &mut Context<Self>) -> Resource<Page> {
        Resource::cached(
            cx,
            QueryKey::new("octave.library", &(tab.name(), sort)),
            FRESH,
            |view| &mut view.items,
            move |client| load(client, tab, sort, None),
        )
    }

    /// Un autre tri : gardé sur l'appareil, et la grille repart de sa première page.
    fn set_sort(&mut self, sort: &'static str, cx: &mut Context<Self>) {
        if sort == self.sort {
            return;
        }
        super::library_chrome::remember_sort(sort, cx);
        self.sort = sort;
        self.items = Self::items(self.tab, sort, cx);
        self.more.clear();
        self.cursor = None;
        self.loaded_more = false;
        cx.notify();
    }

    /// Le curseur de la page suivante (la première page le donne, puis chaque page chargée).
    fn next_cursor(&self) -> Option<String> {
        if !self.loaded_more {
            self.items.get().and_then(|(_, next)| next.clone())
        } else {
            self.cursor.clone()
        }
    }

    /// Charge la page suivante (une à la fois).
    fn fetch_more(&mut self, cx: &mut Context<Self>) {
        let Some(cursor) = self.next_cursor() else { return };
        if self.fetching {
            return;
        }
        self.fetching = true;
        let (client, tab, sort) = (tentacle_gpui_kit::engine::client(cx), self.tab, self.sort);
        cx.spawn(async move |view, cx| {
            let page = load(client, tab, sort, Some(cursor)).await;
            let _ = view.update(cx, |view, cx| {
                view.fetching = false;
                if let Ok((items, next)) = page {
                    view.more.extend(items);
                    view.cursor = next;
                    view.loaded_more = true;
                }
                cx.notify();
            });
        })
        .detach();
    }
}

impl LibraryView {
    /// `LoadMore` : « Afficher plus » (une pilule `--fill-soft`), et la page suivante demandée dès que le
    /// bas de la grille approche (600 points, `IntersectionObserver` du web).
    fn load_more(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        self.next_cursor()?;
        let p = theme::palette();
        let me = cx.entity().downgrade();
        let viewport = f32::from(window.viewport_size().height);
        let sentinel = canvas(
            move |bounds, window, cx| {
                watch_below(bounds, 600.0, window);
                if f32::from(bounds.origin.y) < viewport + 600.0 {
                    let _ = me.update(cx, |view, cx| view.fetch_more(cx));
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .size_full();
        let button = div()
            .id("octave-library-more")
            .rounded_full()
            .bg(p.fill_soft)
            .px_4()
            .py_2()
            .text_sm()
            .font_weight(WEIGHT_SEMIBOLD)
            .text_color(p.text_secondary)
            .when(self.fetching, |button| button.opacity(0.5))
            .when(!self.fetching, |button| {
                button
                    .cursor_pointer()
                    .hover(move |style| style.bg(p.fill_strong).text_color(p.text_primary))
                    .on_click(cx.listener(|view, _, _, cx| view.fetch_more(cx)))
            })
            .child(t!("music:library.more"));
        Some(
            div()
                .relative()
                .flex()
                .justify_center()
                .py_6()
                .child(sentinel)
                .child(button)
                .into_any_element(),
        )
    }
}

impl Render for LibraryView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let me: Entity<Self> = cx.entity();
        let measure = me.downgrade();
        let tabs =
            [Tab::Albums, Tab::Artists, Tab::Playlists].map(|tab| super::library_chrome::chip(tab, tab == self.tab));
        // Le tri des albums : SA ligne, sous l'état de la page et au-dessus de la grille (REC-18).
        let sort = (self.tab == Tab::Albums).then(|| {
            let me = cx.entity().downgrade();
            super::library_chrome::sort_row(self.sort, move |sort, cx| {
                let _ = me.update(cx, |view, cx| view.set_sort(sort, cx));
            })
        });
        let state = |shown: AnyElement, sort: Option<AnyElement>| {
            super::library_chrome::panel(Some(shown).into_iter().chain(sort))
        };
        let body: AnyElement = match self.items.state() {
            Loadable::Loading => state(components::loading_state().into_any_element(), sort),
            Loadable::Failed(_) => state(
                crate::components::empty::error(t!("music:common.error"), cx.listener(|view, _, _, cx| view.retry(cx)))
                    .into_any_element(),
                sort,
            ),
            Loadable::Ready((items, _)) if items.is_empty() => state(
                crate::components::empty::empty(
                    Some(tentacle_gpui_kit::icons::Icon::Books),
                    t!("music:views.libraryEmptyTitle"),
                    Some(t!("music:views.libraryEmptyHint")),
                    Vec::new(),
                )
                .into_any_element(),
                sort,
            ),
            Loadable::Ready((first, _)) => {
                let mut items = first.clone();
                items.extend(self.more.iter().cloned());
                let grid = card_grid(&items, self.width, &self.hover, &me, |view| &mut view.hover, window, cx);
                let grid = div().flex().flex_col().child(grid).children(self.load_more(window, cx));
                super::library_chrome::panel(sort.into_iter().chain([grid.into_any_element()]))
            }
        };
        div()
            .flex()
            .flex_col()
            .gap_6()
            .px_6()
            .pb_10()
            .pt_6()
            .child(div().px_2().child(display(t!("music:library.title"), 30.0)))
            .child(div().flex().gap_2().px_2().children(tabs))
            .child(
                div()
                    .relative()
                    .w_full()
                    .child(
                        canvas(
                            move |bounds, _, cx| {
                                let width = f32::from(bounds.size.width);
                                let _ = measure.update(cx, |view, cx| {
                                    if (view.width - width).abs() > 0.5 {
                                        view.width = width;
                                        cx.notify();
                                    }
                                });
                            },
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .w_full()
                        .h(px(1.0)),
                    )
                    .child(body),
            )
    }
}
