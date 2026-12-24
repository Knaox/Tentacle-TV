//! La rubrique « Suggestions pour la suite » sous le dernier titre d'une playlist (S1205) : cinq titres À PART —
//! un titre de rubrique, un espace, jamais mêlés à la liste — que la lecture joue après la playlist. Le moteur
//! décide de tout (`data/continuation.rs` → `octave.pageSuggestions`) : cette vue lui dit que le bas de la page
//! va être vu, le relit quand la file ou son lot change, et montre ce qu'il rend.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{AnyElement, App, Bounds, Context, Pixels, SharedString, Subscription, WeakEntity, Window, canvas, div};
use gpui::{prelude::*, px};
use serde_json::Value;
use tentacle_gpui_kit::carry::watch_below;
use tentacle_gpui_kit::{engine, t};

use super::playlist::PlaylistView;
use crate::components::track_row::{RowShape, RowState, track_row};
use crate::data::continuation::{self, Rubric};
use crate::data::models::Track;
use crate::player::{actions, runtime};

/// La marge sous l'écran où la rubrique compte comme « va être vue » : un écran d'avance.
const AHEAD_SCREENS: f32 = 1.0;

/// Ce que la page tient de sa rubrique.
pub struct PageSuggestions {
    playlist: String,
    /// Les titres de la playlist, dans l'ordre affiché, tels que la page les a dits en dernier.
    tracks: Rc<[Track]>,
    rubric: Rubric,
    /// Le bas de la page a été vu (ou va l'être) : le moteur peut demander le lot.
    near: Rc<Cell<bool>>,
    _events: Subscription,
}

/// Le bas de la liste est-il à l'écran, ou à moins d'un écran dessous ? `top` : sa place dans la fenêtre. PUR.
pub fn about_to_be_seen(top: f32, view: f32) -> bool {
    top < view * (1.0 + AHEAD_SCREENS)
}

impl PageSuggestions {
    pub fn new(playlist: &str, cx: &mut Context<PlaylistView>) -> Self {
        let id = playlist.to_owned();
        Self {
            playlist: playlist.to_owned(),
            tracks: Rc::default(),
            rubric: Rubric::default(),
            near: Rc::new(Cell::new(false)),
            // La file a changé (un lot adopté, la lecture entrée dans un autre lot, la répétition), ou le lot de
            // cette page est arrivé : la rubrique se relit.
            _events: engine::on_event(cx, move |view, event, cx| {
                let Ok(event) = serde_json::to_value(event) else { return };
                if event.get("domain").and_then(Value::as_str) != Some("octave") {
                    return;
                }
                let mine = event.get("playlistId").and_then(Value::as_str) == Some(id.as_str());
                match event.get("type").and_then(Value::as_str) {
                    Some("queueChanged") => view.suggestions.reload(cx),
                    Some("pageSuggestionsChanged") if mine => view.suggestions.reload(cx),
                    _ => {}
                }
            }),
        }
    }

    /// Les titres de la playlist tels qu'ils s'affichent : au premier rendu et à chaque changement, la rubrique
    /// se relit (jamais à chaque rendu).
    pub fn follow(&mut self, tracks: &Rc<[Track]>, cx: &mut Context<PlaylistView>) {
        if Rc::ptr_eq(&self.tracks, tracks) {
            return;
        }
        let before = std::mem::replace(&mut self.tracks, tracks.clone());
        if !before
            .iter()
            .map(|track| &track.key)
            .eq(tracks.iter().map(|track| &track.key))
        {
            self.reload(cx);
        }
    }

    fn reload(&mut self, cx: &mut Context<PlaylistView>) {
        if self.tracks.is_empty() {
            return;
        }
        let client = engine::client(cx);
        let keys: Vec<String> = self.tracks.iter().map(|track| track.key.clone()).collect();
        let (playlist, near) = (self.playlist.clone(), self.near.get());
        cx.spawn(async move |view, cx| {
            let rubric = continuation::page(&client, &playlist, &keys, near).await;
            let _ = view.update(cx, |view, cx| {
                if view.suggestions.rubric != rubric {
                    view.suggestions.rubric = rubric;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// Le relevé posé sous la liste : dès que le bas de la page va être vu, le moteur peut demander le lot — une
    /// fois par page ouverte, pas pour une page qu'on ne descend pas.
    fn probe(&self, view: WeakEntity<PlaylistView>) -> impl IntoElement + use<> {
        let near = self.near.clone();
        canvas(
            move |bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App| {
                let screen = f32::from(window.viewport_size().height);
                if !near.get() {
                    watch_below(bounds, screen * AHEAD_SCREENS, window);
                }
                if near.get() || !about_to_be_seen(f32::from(bounds.origin.y), screen) {
                    return;
                }
                near.set(true);
                cx.defer(move |cx| {
                    let _ = view.update(cx, |view, cx| view.suggestions.reload(cx));
                });
            },
            |_, _, _, _| {},
        )
        .w_full()
        .h_0()
    }

    /// Le relevé, puis la rubrique si le moteur en rend une. `tracks` : la playlist affichée (ce que lance un
    /// titre touché ici) ; `grip` : la liste a ses poignées (la rubrique garde leur place, alignée).
    pub fn render(
        &self,
        tracks: &Rc<[Track]>,
        grip: bool,
        window: &mut Window,
        cx: &mut Context<PlaylistView>,
    ) -> AnyElement {
        let probe = self.probe(cx.entity().downgrade());
        if self.rubric.tracks.is_empty() {
            return div().child(probe).into_any_element();
        }
        let playing = runtime::existing(cx).is_some_and(|player| player.read(cx).snapshot.wants_play);
        let rows: Vec<AnyElement> = self
            .rubric
            .tracks
            .iter()
            .enumerate()
            .map(|(index, track)| {
                let current = self.rubric.current_key.as_deref() == Some(track.key.as_str());
                let (playlist, key, list) = (self.playlist.clone(), track.key.clone(), tracks.clone());
                let on_click = move |_: gpui::Modifiers, cx: &mut App| {
                    if current {
                        actions::simple("toggle", cx);
                    } else {
                        actions::play_suggestion(&playlist, &key, &list, cx);
                    }
                };
                let state = RowState {
                    number: index + 1,
                    current,
                    playing: current && playing,
                    remove: None,
                    index,
                    reorder: None,
                    selected: false,
                    selecting: false,
                    on_select: None,
                    mark_library: false,
                    grip_space: grip,
                };
                let id = SharedString::from(format!("octave-playlist-{}-next-{index}", self.playlist));
                let shape = RowShape {
                    artwork: true,
                    album: true,
                };
                track_row(id, track, shape, state, on_click, window, cx)
            })
            .collect();
        // À part : un grand espace, un titre de rubrique (un cran au-dessus de l'en-tête des colonnes), les rangées.
        div()
            .child(probe)
            .pt_10()
            .child(
                crate::components::heading(t!("music:suggestions.continuous.heading"))
                    .px_2()
                    .pb_3()
                    .text_size(px(18.0))
                    .line_height(px(28.0)),
            )
            .child(div().flex().flex_col().children(rows))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::about_to_be_seen;

    #[test]
    fn le_bas_de_page_compte_des_qu_il_est_a_moins_d_un_ecran_sous_l_ecran() {
        // Écran de 900 : la rubrique à l'écran, ou jusqu'à 900 points dessous.
        assert!(about_to_be_seen(400.0, 900.0));
        assert!(about_to_be_seen(1_799.0, 900.0));
        assert!(!about_to_be_seen(1_800.0, 900.0));
        assert!(
            !about_to_be_seen(50_000.0, 900.0),
            "une longue playlist qu'on ne descend pas"
        );
        // Défilée au-dessus de l'écran : vue.
        assert!(about_to_be_seen(-200.0, 900.0));
    }
}
