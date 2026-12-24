//! Un artiste — `views/ArtistView.tsx` : la tête RONDE (« n parutions »), ses titres phares (cinq,
//! dix dépliés ; la file reprend les dix), puis ses parutions rangées par type (le moteur range :
//! `octave.page` › `releaseGroups`), chacune en grille de cartes.

use std::time::Duration;

use gpui::{AnyElement, Context, Entity, IntoElement, Render, SharedString, Window, canvas, div, prelude::*, px};
use serde_json::{Value, json};
use tentacle_gpui_kit::engine::{Loadable, QueryKey, Refused, Resource};
use tentacle_gpui_kit::{components, engine, t};

use super::home_parts::shelf;
use crate::components::cards::{CardItem, card_grid};
use crate::components::collection_header::{Header, collection_header};
use crate::components::hover::HoverTrack;
use crate::components::scene::{on_stage, plain};
use crate::components::track_list::{ListShape, track_list};
use crate::components::track_row::RowShape;
use crate::data::{door, models::Artist, music};
use crate::player::actions;

const FRESH: Duration = Duration::from_secs(60);
/// `ARTIST_TOP_FOLDED`, `ARTIST_TOP_MAX`.
const TOP_FOLDED: usize = 5;
const TOP_MAX: usize = 10;

/// Un artiste et ses parutions rangées : (clé du groupe, rangs dans `albums`).
#[derive(Clone)]
struct Loaded {
    artist: Artist,
    groups: Vec<(String, Vec<usize>)>,
}

pub struct ArtistView {
    id: String,
    artist: Resource<Loaded>,
    expanded: bool,
    visited: bool,
    width: f32,
    hover: HoverTrack,
}

async fn load(client: tentacle_client::Client, id: String) -> Result<Loaded, Refused> {
    let artist = music::artist(client.clone(), id).await.map_err(Refused::new)?;
    let releases: Vec<Value> = artist
        .albums
        .iter()
        .map(|album| json!({ "kind": album.kind, "releaseDate": album.release_date, "year": album.year }))
        .collect();
    let told = door::ask(
        &client,
        json!({ "type": "page", "op": "releaseGroups", "releases": releases }),
    )
    .await
    .map_err(Refused::new)?;
    let groups = told
        .get("releaseGroups")
        .and_then(Value::as_array)
        .map(|groups| {
            groups
                .iter()
                .filter_map(|group| {
                    let key = group.get("group")?.as_str()?.to_owned();
                    let indices = group
                        .get("indices")?
                        .as_array()?
                        .iter()
                        .filter_map(Value::as_u64)
                        .map(|i| i as usize)
                        .collect();
                    Some((key, indices))
                })
                .collect()
        })
        .unwrap_or_default();
    Ok(Loaded { artist, groups })
}

/// On vise cette page : ce qu'elle demandera part tout de suite, sous la même clé.
pub(super) fn prepare(id: &str, cx: &mut gpui::App) {
    let wanted = id.to_owned();
    engine::prefetch(cx, QueryKey::new("octave.artist", &wanted), FRESH, move |client| {
        load(client, wanted)
    });
}

impl ArtistView {
    /// « Réessayer » : redemande, en gardant l'échec affiché jusqu'à la réponse (`refetch`).
    fn retry(&mut self, cx: &mut Context<Self>) {
        let wanted = self.id.clone();
        self.artist
            .reload(cx, |view| &mut view.artist, move |client| load(client, wanted));
    }

    pub fn new(id: String, cx: &mut Context<Self>) -> Self {
        let wanted = id.clone();
        Self {
            artist: Resource::cached(
                cx,
                QueryKey::new("octave.artist", &id),
                FRESH,
                |view| &mut view.artist,
                move |client| load(client, wanted),
            ),
            id,
            expanded: false,
            visited: false,
            width: 0.0,
            hover: HoverTrack::default(),
        }
    }
}

impl Render for ArtistView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let me: Entity<Self> = cx.entity();
        let loaded = match self.artist.state() {
            Loadable::Ready(loaded) => loaded.clone(),
            Loadable::Loading => {
                return div()
                    .child(plain().child(components::loading_state()))
                    .into_any_element();
            }
            Loadable::Failed(_) => {
                return div()
                    .child(plain().child(crate::components::empty::error(
                        t!("music:artist.notFound"),
                        cx.listener(|view, _, _, cx| view.retry(cx)),
                    )))
                    .into_any_element();
            }
        };
        if !self.visited {
            self.visited = true;
            crate::data::visits::record("artist", loaded.artist.raw.clone(), cx);
        }
        let artist = &loaded.artist;
        let context = format!("artist:{}", self.id);
        let top: Vec<_> = artist.top_tracks.iter().take(TOP_MAX).cloned().collect();
        let (play_top, shuffle_top) = (top.clone(), top.clone());
        let (play_context, shuffle_context) = (context.clone(), context.clone());
        let releases = artist.albums.len();
        let extra =
            on_stage(|| crate::components::shelf_heart::shelf_heart("artists", artist.jellyfin_id.as_deref(), cx));
        let header = collection_header(
            Header {
                id: SharedString::from(format!("octave-artist-{}", self.id)),
                kicker: t!("music:artist.kicker"),
                title: artist.name.clone(),
                // Sans photo : les couleurs de sa première parution.
                artwork_url: artist.image_url.clone(),
                artist: true,
                meta: (releases > 0).then(|| {
                    div()
                        .child(t!("music:views.releases", count = releases))
                        .into_any_element()
                }),
                can_play: !top.is_empty(),
                emblem: None,
                mosaic: Vec::new(),
                description: None,
                extra,
            },
            move |cx| actions::play_list(&play_top, 0, Some(play_context.clone()), cx),
            move |cx| actions::play_shuffled(&shuffle_top, shuffle_context.clone(), cx),
            window,
            cx,
        );
        let mut sections: Vec<AnyElement> = Vec::new();
        if !top.is_empty() {
            let shown: Vec<_> = if self.expanded {
                top.clone()
            } else {
                top.iter().take(TOP_FOLDED).cloned().collect()
            };
            let list = track_list(
                &format!("octave-artist-top-{}", self.id),
                &shown,
                &context,
                ListShape {
                    row: RowShape {
                        artwork: true,
                        album: false,
                    },
                    ..ListShape::default()
                },
                window,
                cx,
            );
            let p = tentacle_gpui_kit::theme::palette();
            let toggle = (top.len() > TOP_FOLDED).then(|| {
                div()
                    .id("octave-artist-more")
                    .mx_2()
                    .cursor_pointer()
                    .text_sm()
                    .font_weight(tentacle_gpui_kit::theme::WEIGHT_SEMIBOLD)
                    .text_color(p.text_tertiary)
                    .hover(move |style| style.text_color(p.text_primary).underline())
                    .child(t!(if self.expanded {
                        "music:views.showLess"
                    } else {
                        "music:views.showMore"
                    }))
                    .on_click(cx.listener(|view, _, _, cx| {
                        view.expanded = !view.expanded;
                        cx.notify();
                    }))
            });
            sections.push(shelf(
                t!("music:artist.top"),
                None,
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(list)
                    .children(toggle)
                    .into_any_element(),
            ));
        }
        for (group, indices) in &loaded.groups {
            let items: Vec<CardItem> = indices
                .iter()
                .filter_map(|index| artist.albums.get(*index).cloned())
                .map(CardItem::Album)
                .collect();
            let grid = card_grid(&items, self.width, &self.hover, &me, |view| &mut view.hover, window, cx);
            sections.push(shelf(
                t!(&format!("music:artist.{group}")),
                None,
                grid.into_any_element(),
            ));
        }
        let measure = me.downgrade();
        div()
            .pb_10()
            .child(header)
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .gap_10()
                    .px_6()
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
                        .left(px(24.0))
                        .right(px(24.0))
                        .h(px(1.0)),
                    )
                    .children(sections),
            )
            .into_any_element()
    }
}
