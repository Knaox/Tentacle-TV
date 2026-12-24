//! Un mix du jour — `home/MixView.tsx` : la tête (« MIX DU JOUR », sa mosaïque, ses artistes,
//! « n titres », « Renouvelé chaque jour »), puis ses titres. Le mix vient de l'accueil du cœur
//! (même demande, gardée en cache) : aucune requête de plus.

use std::time::Duration;

use gpui::{Context, IntoElement, Render, SharedString, Window, div, prelude::*, px};
use tentacle_gpui_kit::engine::{Loadable, QueryKey, Refused, Resource};
use tentacle_gpui_kit::{components, t, theme};

use crate::components::collection_header::{Header, collection_header};
use crate::components::scene::{after, on_stage, plain};
use crate::components::track_list::{ListShape, track_list};
use crate::components::track_row::RowShape;
use crate::data::music::{self, Home};
use crate::player::actions;

const FRESH: Duration = Duration::from_secs(60);

pub struct MixView {
    id: String,
    home: Resource<Home>,
}

async fn load(client: tentacle_client::Client) -> Result<Home, Refused> {
    music::home(client).await.map_err(Refused::new)
}

impl MixView {
    /// « Réessayer » : redemande, en gardant l'échec affiché jusqu'à la réponse (`refetch`).
    fn retry(&mut self, cx: &mut Context<Self>) {
        self.home.reload(cx, |view| &mut view.home, load);
    }

    pub fn new(id: String, cx: &mut Context<Self>) -> Self {
        Self {
            id,
            home: Resource::cached(
                cx,
                QueryKey::new("octave.home", &()),
                FRESH,
                |view| &mut view.home,
                load,
            ),
        }
    }
}

impl Render for MixView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let home = match self.home.state() {
            Loadable::Ready(home) => home.clone(),
            Loadable::Loading => {
                return div()
                    .child(plain().child(components::loading_state()))
                    .into_any_element();
            }
            Loadable::Failed(_) => {
                return div()
                    .child(plain().child(crate::components::empty::error(
                        t!("music:common.error"),
                        cx.listener(|view, _, _, cx| view.retry(cx)),
                    )))
                    .into_any_element();
            }
        };
        let Some(mix) = home.for_you.mixes.iter().find(|mix| mix.id == self.id).cloned() else {
            return div()
                .child(components::empty_state(
                    t!("music:octaveHome.mixNotFound"),
                    String::new(),
                ))
                .into_any_element();
        };
        let context = mix.context();
        let tracks = mix.tracks.clone();
        let subtitle = mix.subtitle();
        let meta = on_stage(|| {
            let p = theme::palette();
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_x(px(6.0))
                .when(!subtitle.is_empty(), |line| {
                    line.child(
                        div()
                            .font_weight(theme::WEIGHT_SEMIBOLD)
                            .text_color(p.text_primary)
                            .child(subtitle.clone()),
                    )
                    .child("·")
                })
                .child(t!("music:octaveHome.mixCount", count = tracks.len()))
                .child("·")
                .child(t!("music:octaveHome.mixFresh"))
        });
        let (play, shuffle) = (tracks.clone(), tracks.clone());
        let (play_context, shuffle_context) = (context.clone(), context.clone());
        let header = collection_header(
            Header {
                id: SharedString::from(format!("octave-mix-{}", self.id)),
                kicker: t!("music:octaveHome.mixKicker"),
                title: mix.title(),
                artwork_url: None,
                artist: false,
                meta: Some(meta.into_any_element()),
                can_play: !tracks.is_empty(),
                emblem: None,
                mosaic: mix.mosaic(),
                color_from: None,
                description: None,
                extra: Vec::new(),
            },
            move |cx| actions::play_list(&play, 0, Some(play_context.clone()), cx),
            move |cx| actions::play_shuffled(&shuffle, shuffle_context.clone(), cx),
            window,
            cx,
        );
        let body = if tracks.is_empty() {
            components::empty_state(t!("music:octaveHome.mixEmpty"), String::new()).into_any_element()
        } else {
            track_list(
                &format!("octave-mix-{}", self.id),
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
            .child(header)
            .child(after().child(body))
            .into_any_element()
    }
}
