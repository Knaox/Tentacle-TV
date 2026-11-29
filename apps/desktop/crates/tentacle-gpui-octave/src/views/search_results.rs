//! Les résultats MONTRÉS d'une recherche validée — `search/SearchResults.tsx`, `SearchAllView.tsx`,
//! `SearchKindView.tsx`, `SearchFilters.tsx` : les puces Tout · Titres · Albums · Artistes · Playlists (la
//! puce vit dans l'adresse, `?f=`, REMPLACÉE : le retour arrière ramène à la recherche précédente), puis la
//! vue « Tout » (titres, 8 ; albums, 12 ; artistes, 6 ; playlists, 6 — « Tout afficher » mène à la puce) ou
//! la liste ENTIÈRE d'une puce. La page est celle que le MOTEUR met en page (`searchLayout`), bibliothèque et
//! extension de musique mêlées : le meilleur résultat n'existe que désigné par l'extension (la bibliothèque seule
//! n'en a pas), et une extension en retard garde sa place (`external_pending`).

use gpui::{AnyElement, Context, SharedString, Window, div, prelude::*, px, relative};
use tentacle_gpui_kit::theme::{self, WEIGHT_MEDIUM};
use tentacle_gpui_kit::{components, route, t};

use super::home_parts::shelf;
use super::search::SearchView;
use crate::components::cards::{CardItem, card_grid};
use crate::components::track_list::{ListShape, track_list};
use crate::components::track_row::RowShape;
use crate::data::models::Album;
use crate::data::search_external::{ExternalPlaylist, Layout};
use crate::paths;

/// Les puces, dans l'ordre (`SEARCH_FILTERS`).
const FILTERS: [&str; 5] = ["all", "tracks", "albums", "artists", "playlists"];
const TRACKS_SHOWN: usize = 8;
const ALBUMS_SHOWN: usize = 12;
const ARTISTS_SHOWN: usize = 6;
const PLAYLISTS_SHOWN: usize = 6;

/// La puce d'une adresse ; « Tout » pour une valeur absente ou inconnue (`parseSearchFilter`).
pub fn parse_filter(raw: Option<&str>) -> &'static str {
    FILTERS.into_iter().find(|filter| Some(*filter) == raw).unwrap_or("all")
}

fn go_filter(query: &str, filter: &str, cx: &mut gpui::App) {
    let mut to = format!("{}?q={}", paths::SEARCH, paths::encode(query));
    if filter != "all" {
        to.push_str(&format!("&f={filter}"));
    }
    route::replace(to.as_str(), cx);
}

fn label(filter: &str) -> String {
    match filter {
        "all" => t!("music:search.filterAll"),
        "tracks" => t!("music:search.tracks"),
        "albums" => t!("music:search.albums"),
        "artists" => t!("music:search.artists"),
        _ => t!("music:search.playlists"),
    }
}

/// `octave-pill` : 36 de haut, `px-4`, 14 / 500 ; la choisie sur `--surface-4` avec son liseré
/// (`shadow-edge`), les autres sur `--fill-subtle`, survol `--fill-medium`.
fn chips(query: &str, current: &str) -> AnyElement {
    let p = theme::palette();
    let pills = FILTERS.into_iter().map(|filter| {
        let selected = filter == current;
        let query = query.to_owned();
        let pill = div()
            .id(SharedString::from(format!("octave-search-filter-{filter}")))
            .h_9()
            .flex()
            .items_center()
            .rounded_full()
            .px_4()
            .text_sm()
            .font_weight(WEIGHT_MEDIUM)
            .cursor_pointer()
            .child(label(filter));
        let pill = if selected {
            pill.bg(p.surface_4)
                .text_color(p.text_primary)
                .shadow(theme::box_shadow(theme::shadows().shadow_edge))
        } else {
            pill.bg(p.fill_subtle)
                .text_color(p.text_secondary)
                .hover(move |style| style.bg(p.fill_medium).text_color(p.text_primary))
        };
        pill.on_click(move |_, _, cx| go_filter(&query, filter, cx))
    });
    div()
        .flex()
        .flex_wrap()
        .gap_2()
        .px_2()
        .children(pills)
        .into_any_element()
}

/// « Tout afficher » (`SeeAll`) : vers la puce de la section.
fn see_all(query: &str, filter: &'static str) -> AnyElement {
    let p = theme::palette();
    let query = query.to_owned();
    div()
        .id(SharedString::from(format!("octave-search-see-all-{filter}")))
        .rounded_full()
        .px_1()
        .text_sm()
        .font_weight(WEIGHT_MEDIUM)
        .text_color(p.text_tertiary)
        .cursor_pointer()
        .hover(move |style| style.text_color(p.text_primary))
        .child(t!("music:search.seeAll"))
        .on_click(move |_, _, cx| go_filter(&query, filter, cx))
        .into_any_element()
}

/// Une playlist de l'extension, montrée comme une carte d'album (sa pochette, son titre, son auteur) ; la carte
/// ouvre SA vue (`/octave/mix/<clé>`), jamais celle d'un album.
fn playlist_card(playlist: &ExternalPlaylist) -> CardItem {
    CardItem::Album(Album {
        // Une clé qui ne se lit pas comme une cible : la carte d'une playlist n'ouvre pas une vue d'album.
        key: format!("octave-external-playlist:{}", playlist.key),
        title: playlist.title.clone(),
        artwork_url: playlist.artwork_url.clone(),
        artists: playlist
            .owner
            .iter()
            .map(|name| crate::data::models::ArtistRef {
                name: name.clone(),
                ..Default::default()
            })
            .collect(),
        raw: playlist.raw.clone(),
        opens: Some(paths::external_playlist(&playlist.key)),
        ..Album::default()
    })
}

/// Les playlists montrées : celles de la bibliothèque, puis celles de l'extension.
fn playlists(layout: &Layout) -> Vec<CardItem> {
    layout
        .library_playlists
        .iter()
        .cloned()
        .map(CardItem::Playlist)
        .chain(layout.external_playlists.iter().map(playlist_card))
        .collect()
}

/// La place gardée de l'extension qui tarde (`RowsSkeleton`, cinq rangées) — « D'autres résultats arrivent ».
fn pending_shelf() -> AnyElement {
    let rows = (0..5).map(|index| {
        div()
            .flex()
            .items_center()
            .gap_3()
            .h(px(56.0))
            .px_2()
            .child(components::skeleton(
                SharedString::from(format!("octave-search-ghost-art-{index}")),
                px(40.0),
                px(40.0),
                px(6.0),
            ))
            .child(components::skeleton(
                SharedString::from(format!("octave-search-ghost-line-{index}")),
                px(220.0),
                px(14.0),
                px(4.0),
            ))
    });
    shelf(
        t!("music:search.externalLoading"),
        None,
        div().flex().flex_col().children(rows).into_any_element(),
    )
}

/// Les sections d'une recherche validée.
pub fn results(
    view: &SearchView,
    layout: Layout,
    external_pending: bool,
    filter: &str,
    window: &mut Window,
    cx: &mut Context<SearchView>,
) -> Vec<AnyElement> {
    let p = theme::palette();
    let query = view.query.clone();
    if layout.empty && !external_pending {
        return vec![
            components::empty_state(
                t!("music:search.nothingFound", query = query),
                t!("music:search.nothingFoundHint"),
            )
            .into_any_element(),
        ];
    }
    let me = cx.entity();
    let context = format!("search:{query}");
    let mut sections = vec![chips(&query, filter)];
    let tracks_of = |id: &'static str,
                     tracks: &[crate::data::models::Track],
                     album: bool,
                     window: &mut Window,
                     cx: &mut Context<SearchView>| {
        track_list(
            id,
            tracks,
            &context,
            ListShape {
                row: RowShape { artwork: true, album },
                mark_library: true,
                ..ListShape::default()
            },
            window,
            cx,
        )
        .into_any_element()
    };
    let grid = |items: Vec<CardItem>, window: &mut Window, cx: &mut Context<SearchView>| {
        card_grid(&items, view.width, &view.hover, &me, |view| &mut view.hover, window, cx).into_any_element()
    };
    if filter == "all" {
        match &layout.top {
            Some(top) => {
                // `lg:grid-cols-[5fr_7fr]` : la carte et ses titres côte à côte, l'un sous l'autre en fenêtre étroite.
                let wide = view.width >= 900.0;
                let more = (layout.tracks.len() > layout.side_tracks.len()).then(|| see_all(&query, "tracks"));
                let side = (!layout.side_tracks.is_empty()).then(|| {
                    shelf(
                        t!("music:search.tracks"),
                        more,
                        tracks_of("octave-search-side", &layout.side_tracks, false, window, cx),
                    )
                });
                let card = super::search_top::card(top, &layout.side_tracks, &context, cx);
                sections.push(
                    div()
                        .flex()
                        .when(!wide, |row| row.flex_col())
                        .gap_6()
                        .child(
                            div()
                                .min_w_0()
                                .when(wide, |cell| cell.w(relative(5.0 / 12.0)))
                                .child(card),
                        )
                        .children(side.map(|side| div().min_w_0().flex_1().child(side)))
                        .into_any_element(),
                );
            }
            None if !layout.tracks.is_empty() => {
                let shown: Vec<_> = layout.tracks.iter().take(TRACKS_SHOWN).cloned().collect();
                let more = (layout.tracks.len() > TRACKS_SHOWN).then(|| see_all(&query, "tracks"));
                sections.push(shelf(
                    t!("music:search.tracks"),
                    more,
                    tracks_of("octave-search-tracks", &shown, true, window, cx),
                ));
            }
            None => {}
        }
        if external_pending {
            sections.push(pending_shelf());
        }
        let mut cards = |title: String,
                         filter: &'static str,
                         items: Vec<CardItem>,
                         shown: usize,
                         window: &mut Window,
                         cx: &mut Context<SearchView>| {
            if items.is_empty() {
                return;
            }
            let more = (items.len() > shown).then(|| see_all(&query, filter));
            let items = items.into_iter().take(shown).collect();
            sections.push(shelf(title, more, grid(items, window, cx)));
        };
        let all_playlists = playlists(&layout);
        cards(
            t!("music:search.albums"),
            "albums",
            layout.albums.into_iter().map(CardItem::Album).collect(),
            ALBUMS_SHOWN,
            window,
            cx,
        );
        cards(
            t!("music:search.artists"),
            "artists",
            layout.artists.into_iter().map(CardItem::Artist).collect(),
            ARTISTS_SHOWN,
            window,
            cx,
        );
        cards(
            t!("music:search.playlists"),
            "playlists",
            all_playlists,
            PLAYLISTS_SHOWN,
            window,
            cx,
        );
        return sections;
    }
    let all_playlists = playlists(&layout);
    let kind: AnyElement = match filter {
        "tracks" if !layout.tracks.is_empty() => tracks_of("octave-search-tracks", &layout.tracks, true, window, cx),
        "albums" if !layout.albums.is_empty() => {
            grid(layout.albums.into_iter().map(CardItem::Album).collect(), window, cx)
        }
        "artists" if !layout.artists.is_empty() => {
            grid(layout.artists.into_iter().map(CardItem::Artist).collect(), window, cx)
        }
        "playlists" if !all_playlists.is_empty() => grid(all_playlists, window, cx),
        _ if external_pending => pending_shelf(),
        _ => div()
            .py_10()
            .text_center()
            .text_sm()
            .text_color(p.text_tertiary)
            .child(t!("music:search.kindEmpty", query = query.clone()))
            .into_any_element(),
    };
    sections.push(
        div()
            .flex()
            .flex_col()
            .gap_3()
            .pt(px(0.0))
            .child(kind)
            .into_any_element(),
    );
    sections
}
