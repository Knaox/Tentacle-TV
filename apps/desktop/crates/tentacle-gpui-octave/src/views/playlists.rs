//! « Playlists » — `views/PlaylistsView.tsx` : le titre de la page, puis la grille des playlists du
//! compte (cartes à jaquette).

use std::time::Duration;

use gpui::{AnyElement, Context, Entity, IntoElement, Render, Window, canvas, div, prelude::*, px};
use tentacle_gpui_kit::engine::{Loadable, QueryKey, Refused, Resource};
use tentacle_gpui_kit::{components, t};

use super::new_playlist::{self, NewPlaylist};
use crate::components::cards::{CardItem, card_grid};
use crate::components::display;
use crate::components::empty::{EmptyAction, empty};
use crate::components::hover::HoverTrack;
use crate::data::{models::Playlist, music};
use tentacle_gpui_kit::icons::Icon;

const FRESH: Duration = Duration::from_secs(60);

pub struct PlaylistsView {
    playlists: Resource<Vec<Playlist>>,
    new: NewPlaylist,
    _new: gpui::Subscription,
    width: f32,
    hover: HoverTrack,
    _changed: gpui::Subscription,
}

async fn load(client: tentacle_client::Client) -> Result<Vec<Playlist>, Refused> {
    music::playlists(client).await.map_err(Refused::new)
}

impl PlaylistsView {
    /// « Réessayer » : redemande, en gardant l'échec affiché jusqu'à la réponse (`refetch`).
    fn retry(&mut self, cx: &mut Context<Self>) {
        self.playlists.reload(cx, |view| &mut view.playlists, load);
    }

    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let (new, watch) = NewPlaylist::new(window, cx);
        Self {
            new,
            _new: watch,
            _changed: crate::data::playlist_add::observe(cx, |view, cx| view.retry(cx)),
            playlists: Resource::cached(
                cx,
                QueryKey::new("octave.playlists", &()),
                FRESH,
                |view| &mut view.playlists,
                load,
            ),
            width: 0.0,
            hover: HoverTrack::default(),
        }
    }
}

impl Render for PlaylistsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.new.open && std::mem::take(&mut self.new.focus_pending) {
            self.new.input.update(cx, |state, cx| state.focus(window, cx));
        }
        let me: Entity<Self> = cx.entity();
        let measure = me.downgrade();
        let me_new = me.downgrade();
        let writes = crate::data::scope::current(cx).writes;
        let body: AnyElement = match self.playlists.state() {
            Loadable::Loading => components::loading_state().into_any_element(),
            Loadable::Failed(_) => {
                crate::components::empty::error(t!("music:common.error"), cx.listener(|view, _, _, cx| view.retry(cx)))
                    .into_any_element()
            }
            Loadable::Ready(list) if list.is_empty() => {
                // Le formulaire ouvert, la capsule s'efface (`creating ? undefined : …`).
                let open = me.downgrade();
                // Hors ligne, rien ne se crée : l'état vide de la musique gardée (`modeScope`).
                let actions = (!self.new.open && writes)
                    .then(|| EmptyAction {
                        id: "octave-empty-new-playlist",
                        glyph: Icon::Plus,
                        label: t!("music:playlist.new"),
                        run: std::rc::Rc::new(move |cx| {
                            let _ = open.update(cx, |view, cx| {
                                view.new.open = true;
                                view.new.focus_pending = true;
                                cx.notify();
                            });
                        }),
                    })
                    .into_iter()
                    .collect();
                let (title, hint) = if writes {
                    (
                        t!("music:views.playlistsEmptyTitle"),
                        t!("music:views.playlistsEmptyHint"),
                    )
                } else {
                    (t!("musicOffline:view.empty"), t!("musicOffline:view.emptyHint"))
                };
                empty(Some(Icon::Playlist), title, Some(hint), actions).into_any_element()
            }
            Loadable::Ready(list) => {
                let items: Vec<CardItem> = list.iter().cloned().map(CardItem::Playlist).collect();
                card_grid(&items, self.width, &self.hover, &me, |view| &mut view.hover, window, cx).into_any_element()
            }
        };
        div()
            .flex()
            .flex_col()
            .gap_6()
            .px_6()
            .pb_10()
            .pt_6()
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_4()
                    .px_2()
                    .child(display(t!("music:nav.playlists"), 30.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            // « Importer » (`ImportEntryButton`, pilule) : seulement avec `music.playlistImport` (REC-19).
                            .children((writes && super::import_playlist::available(cx)).then(import_button))
                            .children(writes.then(|| {
                                new_playlist::render(
                                    &self.new,
                                    move |open, cx| {
                                        let _ = me_new.update(cx, |view, cx| {
                                            view.new.open = open;
                                            view.new.focus_pending = open;
                                            cx.notify();
                                        });
                                    },
                                    cx,
                                )
                            })),
                    ),
            )
            .child(
                div()
                    .relative()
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

/// « Importer » : la pilule `--fill-soft` (`h-10 px-4`), `ArrowSquareIn` et le mot court.
fn import_button() -> gpui::AnyElement {
    let p = tentacle_gpui_kit::theme::palette();
    div()
        .id("octave-import-entry")
        .flex()
        .h_10()
        .items_center()
        .gap_2()
        .rounded_full()
        .bg(p.fill_soft)
        .px_4()
        .text_sm()
        .font_weight(tentacle_gpui_kit::theme::WEIGHT_SEMIBOLD)
        .text_color(p.text_primary)
        .cursor_pointer()
        .hover(move |style| style.bg(p.fill_strong))
        .children(tentacle_gpui_kit::bench::probe("octave-import-entry"))
        .child(tentacle_gpui_kit::icons::icon(
            tentacle_gpui_kit::icons::Icon::ArrowSquareIn,
            px(16.0),
            p.text_primary,
        ))
        .child(t!("musicImport:entryShort"))
        .on_click(|_, _, cx| super::import_playlist::open(cx))
        .into_any_element()
}
