//! LES DEUX CÔTÉS de l'écoute : la pochette, son titre et ses gestes ; en face, ce qui vient, ou la file entière. Ce qui
//! s'en va y reste le temps de partir (`listening_moves`).
use gpui::{AnyElement, Context, IntoElement, SharedString, Window, div, prelude::*, px};
use tentacle_gpui_kit::motion::mover::mover;
use tentacle_gpui_kit::{t, theme};

use super::listening::ListeningView;
use super::listening_parts::{next_line, words};
use crate::components::artwork::Artwork;
use crate::components::eyebrow;
use crate::data::models::Track;
use crate::player::state::QueueEntry;
use crate::shell::listening_chips;
use crate::shell::now_playing::{COVER, heart, trouble};
use crate::theme as oc;

impl ListeningView {
    /// La pochette, le titre, ses noms, ses gestes.
    pub(super) fn left(
        &self,
        track: &Track,
        side: f32,
        room: f32,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        let menu = SharedString::from("octave-listening-now");
        let snapshot = &self.player.read(cx).snapshot;
        let (format, from_device) = (snapshot.format.clone(), snapshot.from_device);
        let trouble = trouble(snapshot);
        let size = (f32::from(window.viewport_size().width) * 0.046).clamp(38.0, 72.0);
        // Le titre d'avant, le temps qu'il s'en aille.
        let gone = self.moves.words.ghost().map(|(key, old)| {
            div()
                .id("octave-listening-gone")
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .child(mover(key, words(old, size, room)))
        });
        let cover = |id: &'static str, url: Option<&str>| {
            Artwork::new(id, url, px(side))
                .label(track.title.clone())
                .radius(oc::RADIUS_ART_LG)
                .eager()
        };
        // Sous la grande : celle d'avant ; ou, à l'ouverture, la vignette de la barre, le temps qu'elle se décode.
        let turn = &self.moves.cover;
        let before = match turn.before() {
            Some(url) => Some(cover("octave-listening-art-before", Some(url))),
            None => (turn.is_young()).then(|| {
                cover("octave-listening-art-small", track.artwork_url.as_deref())
                    .decoded_at(COVER)
                    .thumb()
            }),
        };
        let before = before.map(|before| div().absolute().inset_0().child(before.render(cx)));
        let over = before.is_some();
        let gestures = div()
            .mt(px(12.0))
            .ml(px(-10.0))
            .flex()
            .flex_wrap()
            .items_center()
            .gap_y_1()
            .child(heart(track, cx).size_10())
            .children(crate::components::quick_add::quick_add(&menu, track, cx).map(|button| button.size_10()))
            .child(crate::components::track_menu::track_menu(
                &menu, track, true, 1.0, None, None, cx,
            ))
            .child(
                div()
                    .ml(px(10.0))
                    .child(listening_chips::chips(track, format.as_ref(), from_device)),
            );
        div()
            .min_w_0()
            .child(mover(
                self.moves.key("art"),
                div()
                    .relative()
                    .size(px(side))
                    .rounded(oc::RADIUS_ART_LG)
                    .shadow(oc::shadow_art_lg())
                    .child(self.moves.flies())
                    .children(before)
                    .child(mover(
                        self.moves.cover.key(),
                        cover("octave-listening-art", track.artwork_url.as_deref())
                            .over(over)
                            .render(cx),
                    )),
            ))
            .child(
                div()
                    .relative()
                    .mt(px(22.0))
                    .children(gone)
                    .child(mover(self.moves.words.key(), words(track, size, room))),
            )
            .children(trouble.map(|text| {
                div()
                    .mt(px(6.0))
                    .text_size(px(15.0))
                    .text_color(theme::palette().status_error_fg)
                    .child(text)
            }))
            .child(gestures)
    }

    /// Ce qui vient ; ou la file entière (`whole`), si on l'a demandée.
    fn right(
        &self,
        whole: bool,
        height: f32,
        coming: &[QueueEntry],
        size: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if whole {
            return div()
                .w_full()
                .h(px(height))
                .ml(px(-16.0))
                .child(self.queue.clone())
                .into_any_element();
        }
        let p = theme::palette();
        div()
            .w_full()
            .min_w_0()
            .child(eyebrow(t!("music:queue.upNext")).pb(px(14.0)))
            .when(coming.is_empty(), |column| {
                column.child(
                    div()
                        .text_size(px(17.0))
                        .text_color(p.text_secondary)
                        .child(t!("music:queue.empty")),
                )
            })
            .children(
                coming
                    .iter()
                    .enumerate()
                    .map(|(index, entry)| mover(self.moves.key(&entry.uid), next_line(entry, index, size, window, cx))),
            )
            .into_any_element()
    }

    /// La suite ou la file, et celle des deux qui s'en va.
    pub(super) fn aside(
        &self,
        whole: bool,
        height: f32,
        coming: &[QueueEntry],
        size: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        let gone = self.moves.side.ghost().map(|(key, whole)| {
            let gone = self.right(*whole, height, coming, size, window, cx);
            div()
                .id("octave-listening-aside-gone")
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .child(mover(key, div().w_full().child(gone)))
        });
        let shown = self.right(whole, height, coming, size, window, cx);
        div()
            .relative()
            .flex_1()
            .min_w_0()
            .children(gone)
            .child(mover(self.moves.side.key(), div().w_full().child(shown)))
    }
}
