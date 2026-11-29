//! Choisir une playlist pour un titre, ou en CRÉER une — `actions/playlistChooser.tsx` : sur la modale du kit
//! (400 de large), « Ajouter « titre » à… » (`oc-heading text-lg`), le champ « Nom de la nouvelle
//! playlist » et « Créer » (`.octave-solid`), puis les playlists modifiables, une rangée de 44 chacune.
//! « Nouvelle playlist… » du menu d'un titre l'ouvre ; un nom, puis le titre y entre aussitôt. Avec plusieurs
//! titres (« Ajouter tous les titres à une playlist » d'un album, d'une playlist) : « Ajouter n titres à… »,
//! l'ordre gardé, les doublons au choix (`playlist_pick::add_many_to`).

use gpui::{
    App, AppContext, Context, Entity, IntoElement, Render, SharedString, Subscription, Window, div, prelude::*, px,
};
use tentacle_gpui_kit::components::{Field, InputEvent, InputState, modal};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::t;
use tentacle_gpui_kit::theme::{self, FONT_DISPLAY, WEIGHT_650, WEIGHT_SEMIBOLD};

use crate::data::models::Track;
use crate::data::{playlist_add, playlist_pick};
use crate::theme as oc;

pub struct PlaylistChooser {
    tracks: Vec<Track>,
    name: Entity<InputState>,
    busy: bool,
    /// Le champ prend le focus au premier rendu (la modale prend le sien à l'ouverture).
    focus_pending: bool,
    _enter: Subscription,
    _edits: Subscription,
}

/// Ouvre le choix pour ces titres (un seul : le menu d'un titre ; plusieurs : tout un album, une playlist).
pub fn open(tracks: Vec<Track>, cx: &mut App) {
    let tracks: Vec<Track> = tracks.into_iter().filter(|track| track.jellyfin_id.is_some()).collect();
    if tracks.is_empty() {
        return;
    }
    modal::open(cx, 400.0, move |window, cx| {
        cx.new(|cx| PlaylistChooser::new(tracks, window, cx)).into()
    });
}

impl PlaylistChooser {
    fn new(tracks: Vec<Track>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let name = cx.new(|cx| InputState::new(window, cx).placeholder(t!("music:playlist.newPlaceholder")));
        let enter = cx.subscribe(&name, |view, _, event: &InputEvent, cx| {
            if let InputEvent::PressEnter { .. } = event {
                view.create(cx);
            }
        });
        let edits = cx.observe(&name, |_, _, cx| cx.notify());
        Self {
            tracks,
            name,
            busy: false,
            focus_pending: true,
            _enter: enter,
            _edits: edits,
        }
    }

    fn create(&mut self, cx: &mut Context<Self>) {
        let name = self.name.read(cx).value().trim().to_owned();
        if name.is_empty() || self.busy {
            return;
        }
        self.busy = true;
        cx.notify();
        let me = cx.weak_entity();
        playlist_pick::create_and_add(
            &self.tracks,
            name,
            move |done, cx| {
                if done {
                    modal::close(cx);
                } else {
                    let _ = me.update(cx, |view, cx| {
                        view.busy = false;
                        cx.notify();
                    });
                }
            },
            cx,
        );
    }
}

impl Render for PlaylistChooser {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if std::mem::take(&mut self.focus_pending) {
            self.name.update(cx, |state, cx| state.focus(window, cx));
        }
        let oc = oc::palette();
        let p = theme::palette();
        let ready = !self.name.read(cx).value().trim().is_empty() && !self.busy;
        let create = div()
            .id("octave-chooser-create")
            .flex()
            .min_h(px(44.0))
            .flex_none()
            .items_center()
            .gap(px(6.0))
            .rounded_full()
            .px_4()
            .text_sm()
            .font_weight(WEIGHT_SEMIBOLD)
            .bg(p.cta_primary_bg)
            .text_color(p.cta_primary_fg)
            .child(icon(Icon::Plus, px(16.0), p.cta_primary_fg))
            .child(t!("music:playlist.create"))
            .when(!ready, |button| button.opacity(0.5))
            .when(ready, |button| {
                button
                    .cursor_pointer()
                    .hover(move |style| style.bg(p.cta_primary_bg_hover))
                    .on_click(cx.listener(|view, _, _, cx| view.create(cx)))
            });
        let playlists = playlist_add::editable(cx);
        let rows = playlists.into_iter().enumerate().map(|(index, playlist)| {
            let tracks = self.tracks.clone();
            div()
                .id(SharedString::from(format!("octave-chooser-{index}")))
                .flex()
                .min_h(px(44.0))
                .w_full()
                .items_center()
                .gap_3()
                .rounded(oc::RADIUS_NAV)
                .px_3()
                .text_sm()
                .text_color(p.text_primary)
                .cursor_pointer()
                .hover(move |style| style.bg(oc.hover))
                .child(icon(Icon::Playlist, px(16.0), p.text_tertiary))
                .child(div().truncate().child(playlist.name.clone()))
                .on_click(move |_, _, cx| {
                    modal::close(cx);
                    if let [track] = tracks.as_slice() {
                        playlist_pick::add_to(track, &playlist, false, cx);
                    } else {
                        playlist_pick::add_many_to(&tracks, &playlist, cx);
                    }
                })
        });
        let empty = playlist_add::editable(cx).is_empty();
        let title = match self.tracks.as_slice() {
            [track] => t!("music:playlist.chooseTitle", title = track.title.clone()),
            many => t!("music:selection.chooseTitle", count = many.len()),
        };
        div()
            .flex()
            .flex_col()
            .gap_3()
            .p(px(20.0))
            .child(
                div()
                    .font_family(FONT_DISPLAY)
                    .font_weight(WEIGHT_650)
                    .text_size(px(18.0))
                    .line_height(px(28.0))
                    .text_color(p.text_primary)
                    .child(title),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(div().min_w_0().flex_1().child(Field::new(&self.name)))
                    .child(create),
            )
            .child(
                div()
                    .id("octave-chooser-list")
                    .max_h(px(360.0))
                    .overflow_y_scroll()
                    .when(empty, |list| {
                        list.child(
                            div()
                                .px_3()
                                .py_2()
                                .text_sm()
                                .text_color(p.text_tertiary)
                                .child(t!("music:playlist.none")),
                        )
                    })
                    .children(rows),
            )
    }
}
