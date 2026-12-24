//! La page d'une AMBIANCE (`/octave/mood/:id`) — `moods/MoodView.tsx` : une vue playlist comme une autre — sa tête
//! (son image, son nom, combien de titres viennent de la bibliothèque), Lecture et Aléatoire, puis ses titres. Ce
//! que l'extension de musique de la séance sert : sans elle, « introuvable », sans rien trahir.

use std::time::Duration;

use gpui::{Context, IntoElement, Render, SharedString, Window, div, prelude::*, px, size};
use tentacle_gpui_kit::engine::{Loadable, QueryKey, Resource};
use tentacle_gpui_kit::{components, i18n, t, theme};

use crate::components::collection_header::{Header, art_side, collection_header_art};
use crate::components::count_and_duration;
use crate::components::mood_card::mood_artwork;
use crate::components::scene::{after, on_stage, plain};
use crate::components::track_list::{ListShape, track_list};
use crate::components::track_row::RowShape;
use crate::data::extension::{self, Mood, MoodMix};
use crate::player::actions;
use crate::theme as oc;

/// Une ambiance se garde cinq minutes (`staleTime` de `useMusicMoodMix`).
const FRESH: Duration = Duration::from_secs(300);

pub struct MoodView {
    id: String,
    lang: &'static str,
    mix: Resource<Option<MoodMix>>,
}

impl MoodView {
    pub fn new(id: String, cx: &mut Context<Self>) -> Self {
        let lang = i18n::current_lang().code();
        let wanted = id.clone();
        Self {
            mix: Resource::cached(
                cx,
                QueryKey::new("octave.mood", &(id.clone(), lang)),
                FRESH,
                |view| &mut view.mix,
                move |client| extension::mood(client, wanted, lang.to_owned()),
            ),
            id,
            lang,
        }
    }

    /// « Réessayer » : redemande, en gardant l'échec affiché jusqu'à la réponse.
    fn retry(&mut self, cx: &mut Context<Self>) {
        let (wanted, lang) = (self.id.clone(), self.lang.to_owned());
        self.mix.reload(
            cx,
            |view| &mut view.mix,
            move |client| extension::mood(client, wanted, lang),
        );
    }
}

impl Render for MoodView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mix = match self.mix.state() {
            Loadable::Ready(Some(mix)) => mix.clone(),
            Loadable::Ready(None) => {
                return div()
                    .child(components::empty_state(t!("music:moods.notFound"), String::new()))
                    .into_any_element();
            }
            Loadable::Loading => {
                return div()
                    .child(plain().child(components::loading_state()))
                    .into_any_element();
            }
            Loadable::Failed(_) => {
                return div()
                    .child(plain().child(crate::components::empty::error(
                        t!("music:moods.unavailable"),
                        cx.listener(|view, _, _, cx| view.retry(cx)),
                    )))
                    .into_any_element();
            }
        };
        let context = Mood::context(&self.id);
        let tracks = mix.tracks.clone();
        let owned = tracks.iter().filter(|track| track.jellyfin_id.is_some()).count();
        let total: f64 = tracks.iter().filter_map(|track| track.duration_ms).sum();
        let meta = on_stage(|| {
            let p = theme::palette();
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_x(px(6.0))
                .child(count_and_duration(tracks.len(), Some(total)))
                .when(owned > 0, |line| {
                    line.child("·").child(
                        div()
                            .font_weight(theme::WEIGHT_SEMIBOLD)
                            .text_color(p.text_primary)
                            .child(t!("music:moods.inLibrary", count = owned)),
                    )
                })
        });
        let (play, shuffle) = (tracks.clone(), tracks.clone());
        let (play_context, shuffle_context) = (context.clone(), context.clone());
        let art = {
            let side = art_side(true, window);
            mood_artwork(&mix.mood, size(side, side), oc::RADIUS_ART_LG)
        };
        let header = collection_header_art(
            Header {
                id: SharedString::from(format!("octave-mood-{}", self.id)),
                kicker: t!("music:moods.kicker"),
                title: mix.mood.name.clone(),
                artwork_url: None,
                artist: false,
                meta: Some(meta.into_any_element()),
                can_play: !tracks.is_empty(),
                emblem: None,
                mosaic: Vec::new(),
                color_from: None,
                description: None,
                extra: Vec::new(),
            },
            Some(art.into_any_element()),
            move |cx| actions::play_list(&play, 0, Some(play_context.clone()), cx),
            move |cx| actions::play_shuffled(&shuffle, shuffle_context.clone(), cx),
            window,
            cx,
        );
        let body = if tracks.is_empty() {
            components::empty_state(t!("music:moods.empty"), String::new()).into_any_element()
        } else {
            track_list(
                &format!("octave-mood-{}", self.id),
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
