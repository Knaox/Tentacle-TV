//! Un album — `views/AlbumView.tsx` : la tête (type, artistes, année, nombre de titres, durée),
//! puis ses titres disque par disque, et au dos la date complète et le label. L'en-tête paraît
//! TOUT DE SUITE avec ce que la carte savait (l'instantané) ; les titres arrivent à la réponse.

use std::time::Duration;

use gpui::{AnyElement, Context, IntoElement, Render, SharedString, Window, div, prelude::*, px};
use tentacle_gpui_kit::engine::{Loadable, QueryKey, Refused, Resource};
use tentacle_gpui_kit::{components, engine, t};

use crate::components::cards::{CardItem, card_grid, columns_for};
use crate::components::collection_header::{Header, art_side, collection_header};
use crate::components::hover::HoverTrack;
use crate::components::scene::{after, content_width, on_stage, plain};
use crate::components::track_list::{ListShape, track_list};
use crate::components::track_row::RowShape;
use crate::data::models::AudioFormat;
use crate::data::{known, models::Album, music};
use crate::player::actions;
use crate::theme as oc;

const FRESH: Duration = Duration::from_secs(60);

pub struct AlbumView {
    id: String,
    /// Ce que la carte savait (en tête tout de suite, avant la réponse).
    preview: Option<Album>,
    album: Resource<Album>,
    visited: bool,
    /// La qualité de la parution (`bestFormat`, la règle du moteur), demandée une fois l'album là.
    best: Option<AudioFormat>,
    best_asked: bool,
    /// L'artiste de l'album : ses autres parutions, sous la liste.
    artist: Resource<super::artist::Loaded>,
    hover: HoverTrack,
}

async fn load(client: tentacle_client::Client, id: String) -> Result<Album, Refused> {
    music::album(client, id).await.map_err(Refused::new)
}

/// On vise cette page : ce qu'elle demandera part tout de suite, sous la même clé.
pub(super) fn prepare(id: &str, cx: &mut gpui::App) {
    let wanted = id.to_owned();
    engine::prefetch(cx, QueryKey::new("octave.album", &wanted), FRESH, move |client| {
        load(client, wanted)
    });
}

impl AlbumView {
    pub(super) fn set_best(&mut self, best: Option<AudioFormat>) {
        self.best = best;
    }

    /// « Réessayer » : redemande, en gardant l'échec affiché jusqu'à la réponse (`refetch`).
    fn retry(&mut self, cx: &mut Context<Self>) {
        let wanted = self.id.clone();
        self.album
            .reload(cx, |view| &mut view.album, move |client| load(client, wanted));
    }

    pub fn new(id: String, cx: &mut Context<Self>) -> Self {
        let wanted = id.clone();
        Self {
            preview: known::album(&id, cx),
            visited: false,
            best: None,
            best_asked: false,
            artist: Resource::idle(),
            hover: HoverTrack::default(),
            album: Resource::cached(
                cx,
                QueryKey::new("octave.album", &id),
                FRESH,
                |view| &mut view.album,
                move |client| load(client, wanted),
            ),
            id,
        }
    }
}

impl AlbumView {
    /// « D'autres de … » : une rangée pleine des autres parutions de l'artiste.
    fn others(&self, album: &Album, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let artist = &self.artist.get()?.artist;
        let width = content_width(window, cx);
        let items: Vec<CardItem> = artist
            .albums
            .iter()
            .filter(|other| other.key != album.key)
            .take(columns_for(width).0)
            .cloned()
            .map(CardItem::Album)
            .collect();
        if items.is_empty() {
            return None;
        }
        let title = t!("mueOctave:moreFrom", artist = artist.name.clone());
        let me = cx.entity();
        let cards = card_grid(&items, width, &self.hover, &me, |view| &mut view.hover, window, cx);
        let shelf = super::home_parts::shelf(title, None, cards.into_any_element());
        Some(div().mt(px(50.0)).child(shelf).into_any_element())
    }
}

impl Render for AlbumView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = oc::palette().base;
        let mut asked = None;
        let (album, full) = match self.album.state() {
            Loadable::Ready(album) => {
                // Une fois par page ouverte (`useRecordVisit`).
                if !self.visited {
                    self.visited = true;
                    crate::data::visits::record("album", album.raw.clone(), cx);
                }
                if !self.best_asked {
                    self.best_asked = true;
                    super::album_meta::ask_best(album, cx);
                    asked = album.artists.first().and_then(|artist| artist.jellyfin_id.clone());
                }
                (Some(album.clone()), true)
            }
            Loadable::Loading => (self.preview.clone(), false),
            Loadable::Failed(_) if self.preview.is_none() => {
                return div()
                    .child(plain().child(crate::components::empty::error(
                        t!("music:album.notFound"),
                        cx.listener(|view, _, _, cx| view.retry(cx)),
                    )))
                    .into_any_element();
            }
            Loadable::Failed(_) => (self.preview.clone(), false),
        };
        if let Some(id) = asked {
            self.artist = Resource::cached(
                cx,
                QueryKey::new("octave.artist", &id),
                super::artist::FRESH,
                |view| &mut view.artist,
                move |client| super::artist::load(client, id),
            );
        }
        let Some(album) = album else {
            // Aucune carte connue : la place de la tête et des rangées (squelettes à la forme de la page).
            let side = art_side(false, window);
            return plain()
                .child(
                    div()
                        .flex()
                        .items_end()
                        .gap(px(40.0))
                        .child(components::skeleton(
                            "octave-album-skel-art",
                            side,
                            side,
                            oc::RADIUS_ART_LG,
                        ))
                        .child(components::skeleton(
                            "octave-album-skel-title",
                            px(360.0),
                            px(96.0),
                            px(12.0),
                        )),
                )
                .into_any_element();
        };
        let context = format!("album:{}", self.id);
        let kind = album.kind.clone().unwrap_or_else(|| "album".to_owned());
        let tracks = album.tracks.clone();
        let (play_tracks, shuffle_tracks) = (tracks.clone(), tracks.clone());
        let (play_context, shuffle_context) = (context.clone(), context.clone());
        let artists = album.artist_line();
        let keep = on_stage(|| {
            crate::components::keep_button::keep_button(
                crate::components::keep_button::KeepSubject {
                    kind: "album",
                    collection_key: album.key.clone(),
                    title: album.title.clone(),
                    subtitle: (!artists.is_empty()).then_some(artists),
                    tracks: &tracks,
                },
                cx,
            )
        });
        let extra = on_stage(|| {
            // Hors ligne, rien ne s'écrit (`modeScope`) : ni cœur.
            let writes = crate::data::scope::current(cx).writes;
            let heart = writes
                .then(|| crate::components::shelf_heart::shelf_heart("albums", album.jellyfin_id.as_deref(), cx))
                .flatten();
            let add_all = crate::components::add_all::add_all_button(&format!("octave-album-{}", self.id), &tracks);
            (heart.is_some() || keep.is_some() || add_all.is_some()).then(|| {
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .children(heart)
                    .children(keep)
                    .children(add_all)
                    .into_any_element()
            })
        });
        let header = collection_header(
            Header {
                id: SharedString::from(format!("octave-album-{}", self.id)),
                kicker: t!(&format!("music:album.kind.{kind}")),
                title: album.title.clone(),
                artwork_url: album.artwork_url.clone(),
                artist: false,
                meta: Some(on_stage(|| {
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_x(px(6.0))
                        .child(super::album_meta::meta(&album, full, self.best.as_ref()))
                        .children(crate::components::kept_size::kept_size(
                            "album", &album.key, &tracks, cx,
                        ))
                        .into_any_element()
                })),
                can_play: !tracks.is_empty(),
                emblem: None,
                mosaic: Vec::new(),
                color_from: None,
                description: None,
                extra,
            },
            move |cx| actions::play_list(&play_tracks, 0, Some(play_context.clone()), cx),
            move |cx| actions::play_shuffled(&shuffle_tracks, shuffle_context.clone(), cx),
            window,
            cx,
        );
        let discs = {
            let mut numbers: Vec<i64> = tracks
                .iter()
                .map(|track| track.disc_number.unwrap_or(1.0) as i64)
                .collect();
            numbers.dedup();
            numbers.len() > 1
        };
        let list = if full {
            track_list(
                &format!("octave-album-{}", self.id),
                &tracks,
                &context,
                ListShape {
                    row: RowShape::default(),
                    track_numbers: true,
                    header: true,
                    discs,
                    ..ListShape::default()
                },
                window,
                cx,
            )
            .into_any_element()
        } else {
            div()
                .flex()
                .flex_col()
                .children((0..8).map(|i| {
                    div()
                        .h(px(52.0))
                        .px_2()
                        .flex()
                        .items_center()
                        .child(components::skeleton(
                            SharedString::from(format!("octave-album-skel-{i}")),
                            px(280.0),
                            px(14.0),
                            px(4.0),
                        ))
                }))
                .into_any_element()
        };
        let footer = full.then(|| {
            div()
                .mt_6()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .px_2()
                .text_xs()
                .text_color(p.text_tertiary)
                .children(album.label.clone().map(|label| div().child(format!("℗ {label}"))))
        });
        let others = self.others(&album, window, cx);
        div()
            .pb_10()
            .child(header)
            .child(after().child(list).children(footer).children(others))
            .into_any_element()
    }
}
