//! Une playlist HORS bibliothèque (`/octave/mix/<clé>`) — `views/ExternalPlaylistView.tsx` : celle de l'extension de
//! musique de la séance. Sa tête (pochette, nom, qui l'a composée, nombre de titres et durée), Lecture et Aléatoire,
//! puis ses titres. Lecture seule : ce n'est pas une playlist Jellyfin. Sa vue est demandée à l'extension par la clé
//! (`ext:<extension>:<id>`) ; sans extension, ou une playlist qu'elle ne sert plus : « introuvable ».

use std::time::Duration;

use gpui::{Context, IntoElement, Render, SharedString, Window, div, prelude::*, px};
use tentacle_gpui_kit::engine::{Loadable, QueryKey, Refused, Resource};
use tentacle_gpui_kit::{components, t};

use crate::components::collection_header::{Header, back_row, collection_header};
use crate::components::count_and_duration;
use crate::components::track_list::{ListShape, track_list};
use crate::components::track_row::RowShape;
use crate::data::music::{self, ExternalPlaylistDetail};
use crate::player::actions;

/// Gardée cinq minutes, comme une ambiance.
const FRESH: Duration = Duration::from_secs(300);

pub struct ExternalPlaylistView {
    key: String,
    detail: Resource<ExternalPlaylistDetail>,
}

async fn load(client: tentacle_client::Client, key: String) -> Result<ExternalPlaylistDetail, Refused> {
    music::external_playlist(client, key).await.map_err(Refused::new)
}

impl ExternalPlaylistView {
    pub fn new(key: String, cx: &mut Context<Self>) -> Self {
        let wanted = key.clone();
        Self {
            detail: Resource::cached(
                cx,
                QueryKey::new("octave.externalPlaylist", &key),
                FRESH,
                |view| &mut view.detail,
                move |client| load(client, wanted),
            ),
            key,
        }
    }

    /// « Réessayer » : redemande, en gardant l'échec affiché jusqu'à la réponse.
    fn retry(&mut self, cx: &mut Context<Self>) {
        let wanted = self.key.clone();
        self.detail
            .reload(cx, |view| &mut view.detail, move |client| load(client, wanted));
    }
}

impl Render for ExternalPlaylistView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let detail = match self.detail.state() {
            Loadable::Ready(detail) => detail.clone(),
            Loadable::Loading => {
                return div()
                    .child(back_row())
                    .child(components::loading_state())
                    .into_any_element();
            }
            Loadable::Failed(_) => {
                return div()
                    .child(back_row())
                    .child(crate::components::empty::error(
                        t!("music:playlist.notFound"),
                        cx.listener(|view, _, _, cx| view.retry(cx)),
                    ))
                    .into_any_element();
            }
        };
        // Le contexte de lecture : la playlist elle-même (sa file, sa mémoire de l'aléatoire).
        let context = format!("playlist:{}", self.key);
        let tracks = detail.tracks.clone();
        let total: f64 = tracks.iter().filter_map(|track| track.duration_ms).sum();
        let meta = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x(px(6.0))
            .when_some(detail.owner.clone(), |line, owner| line.child(owner).child("·"))
            .child(count_and_duration(tracks.len(), Some(total)));
        let (play, shuffle) = (tracks.clone(), tracks.clone());
        let (play_context, shuffle_context) = (context.clone(), context.clone());
        let header = collection_header(
            Header {
                id: SharedString::from(format!("octave-xpl-{}", self.key)),
                kicker: t!("music:playlist.kicker"),
                title: detail.title.clone(),
                artwork_url: detail.artwork_url.clone(),
                round: false,
                meta: Some(meta.into_any_element()),
                can_play: !tracks.is_empty(),
                emblem: None,
                sub: true,
                mosaic: Vec::new(),
                description: None,
                extra: None,
            },
            move |cx| actions::play_list(&play, 0, Some(play_context.clone()), cx),
            move |cx| actions::play_shuffled(&shuffle, shuffle_context.clone(), cx),
            cx,
        );
        let body = if tracks.is_empty() {
            components::empty_state(t!("music:playlist.empty"), String::new()).into_any_element()
        } else {
            track_list(
                &format!("octave-xpl-{}", self.key),
                &tracks,
                &context,
                ListShape {
                    row: RowShape {
                        artwork: true,
                        album: true,
                    },
                    header: true,
                    ..ListShape::default()
                },
                window,
                cx,
            )
            .into_any_element()
        };
        div()
            .pb_10()
            .child(back_row())
            .child(header)
            .child(div().px_6().child(body))
            .into_any_element()
    }
}
