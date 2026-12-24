//! Une playlist — `views/PlaylistView.tsx` : la tête (sa mosaïque, « Playlist », son nom, sa
//! description, « n titres · durée »), puis ses titres (pochette, album, en-tête de colonnes).

use std::time::Duration;

use gpui::{Context, IntoElement, Render, SharedString, Window, div, prelude::*};
use tentacle_gpui_kit::engine::{Loadable, QueryKey, Refused, Resource};
use tentacle_gpui_kit::{components, engine, t};

use crate::components::collection_header::{Header, collection_header};
use crate::components::count_and_duration;
use crate::components::list_arrange::{Arranged, ListSearch, arrange, no_match};
use crate::components::scene::{after, on_stage, plain};
use crate::components::track_list::{ListShape, Removable, track_list};
use crate::components::track_row::RowShape;
use crate::data::{list_view, models::PlaylistDetail, music};
use crate::player::actions;

const FRESH: Duration = Duration::from_secs(30);

pub struct PlaylistView {
    id: String,
    detail: Resource<PlaylistDetail>,
    /// « Chercher dans la liste » (créé au premier rendu : il veut la fenêtre).
    search: Option<ListSearch>,
    /// « Suggestions pour la suite », sous le dernier titre (S1205).
    pub(super) suggestions: super::playlist_suggestions::PageSuggestions,
    _entries: gpui::Subscription,
    _enrich: gpui::Subscription,
}

async fn load(client: tentacle_client::Client, id: String) -> Result<PlaylistDetail, Refused> {
    use crate::data::playlist_pending::{merge_pending, read_pending};
    // Les attentes de l'extension D'ABORD (M-19) : une attente close entre les deux lectures a déjà son entrée.
    let pending = read_pending(&client).await;
    let detail = music::playlist(client.clone(), id.clone())
        .await
        .map_err(Refused::new)?;
    // Ce que l'extension de musique tient encore pour cette playlist, à sa place (`mergePlaylist`).
    Ok(merge_pending(&client, &id, detail, pending).await)
}

/// On vise cette page : ce qu'elle demandera part tout de suite, sous la même clé.
pub(super) fn prepare(id: &str, cx: &mut gpui::App) {
    let wanted = id.to_owned();
    engine::prefetch(cx, QueryKey::new("octave.playlist", &wanted), FRESH, move |client| {
        load(client, wanted)
    });
}

impl PlaylistView {
    /// « Réessayer » : redemande, en gardant l'échec affiché jusqu'à la réponse (`refetch`).
    fn retry(&mut self, cx: &mut Context<Self>) {
        let wanted = self.id.clone();
        self.detail
            .reload(cx, |view| &mut view.detail, move |client| load(client, wanted));
    }

    pub fn new(id: String, cx: &mut Context<Self>) -> Self {
        let wanted = id.clone();
        Self {
            detail: Resource::cached(
                cx,
                QueryKey::new("octave.playlist", &id),
                FRESH,
                |view| &mut view.detail,
                move |client| load(client, wanted),
            ),
            // Enrichir (M-18) : l'état de cette playlist, relu à l'ouverture ; un geste ou `music:enrich` le remplace.
            _enrich: {
                crate::data::enrich_gestures::load(&id, cx);
                cx.observe_global::<crate::data::enrich_gestures::EnrichStates>(|_, cx| cx.notify())
            },
            _entries: crate::data::playlist_add::observe(cx, |view, cx| {
                let wanted = view.id.clone();
                view.detail
                    .reload(cx, |view| &mut view.detail, move |client| load(client, wanted));
            }),
            suggestions: super::playlist_suggestions::PageSuggestions::new(&id, cx),
            search: None,
            id,
        }
    }
}

impl Render for PlaylistView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let detail = match self.detail.state() {
            Loadable::Ready(detail) => detail.clone(),
            Loadable::Loading => {
                return div()
                    .child(plain().child(components::loading_state()))
                    .into_any_element();
            }
            Loadable::Failed(_) => {
                return div()
                    .child(plain().child(crate::components::empty::error(
                        t!("music:playlist.notFound"),
                        cx.listener(|view, _, _, cx| view.retry(cx)),
                    )))
                    .into_any_element();
            }
        };
        let context = format!("playlist:{}", self.id);
        // L'ordre du compte (`useListOrder`) : trié, filtré, cherché par la règle du moteur ; la lecture suit l'ordre
        // AFFICHÉ, le compte et la durée de la tête, la liste entière.
        let search = self.search.get_or_insert_with(|| ListSearch::new(&context, window, cx));
        let rows: Vec<serde_json::Value> = detail
            .entries
            .iter()
            .map(|entry| list_view::row(&entry.track, Some(&entry.stats)))
            .collect();
        let arranged = arrange(&context, &rows, detail.playlist.shared(), search, window, cx);
        let (entries, bar, can_drag) = match arranged {
            Arranged::Natural => (detail.entries.clone(), None, true),
            Arranged::Waiting => {
                return div()
                    .child(plain().child(components::loading_state()))
                    .into_any_element();
            }
            Arranged::Ready { order, bar, can_drag } => (
                order.into_iter().map(|at| detail.entries[at].clone()).collect(),
                Some(bar),
                can_drag,
            ),
        };
        // Les suggestions d'Enrichir à leur place stable, dans l'ordre AFFICHÉ (la lecture le suit) ; une liste
        // filtrée (recherche, « non écoutés »…) n'en montre pas.
        let enrich = crate::data::enrich_gestures::state(&self.id, cx).unwrap_or_default();
        let entries = if entries.len() == detail.entries.len() {
            crate::data::enrich::interleave(&self.id, entries, &enrich)
        } else {
            entries
        };
        let total = detail.tracks();
        let duration: f64 = total.iter().filter_map(|track| track.duration_ms).sum();
        let tracks: Vec<crate::data::models::Track> = entries.iter().map(|entry| entry.track.clone()).collect();
        // La rubrique des suggestions suit la playlist ENTIÈRE dans l'ordre affiché ; une liste filtrée n'en a pas.
        let whole = entries.len() >= detail.entries.len();
        if whole {
            self.suggestions.follow(&tracks, cx);
        }
        let (play, shuffle) = (tracks.clone(), tracks.clone());
        let (play_context, shuffle_context) = (context.clone(), context.clone());
        let keep = on_stage(|| {
            crate::components::keep_button::keep_button(
                crate::components::keep_button::KeepSubject {
                    kind: "playlist",
                    collection_key: format!("jf:{}", self.id),
                    title: detail.playlist.name.clone(),
                    subtitle: None,
                    tracks: &total,
                },
                cx,
            )
        });
        let extra = on_stage(|| {
            // Hors ligne, rien ne s'écrit (`modeScope`) : ni cœur, ni import, ni menu de la playlist.
            let writes = crate::data::scope::current(cx).writes;
            let heart = writes
                .then(|| {
                    crate::components::shelf_heart::shelf_heart(
                        "playlists",
                        Some(detail.playlist.jellyfin_id.as_str()),
                        cx,
                    )
                })
                .flatten();
            let share = writes
                .then(|| crate::components::collection_menu::share_button(&detail.playlist, cx))
                .flatten();
            // Un album : à la fin de CETTE playlist (`ImportIntoButton`).
            let import = writes
                .then(|| super::import_entry::into_button(&detail.playlist))
                .flatten();
            let add_all = crate::components::add_all::add_all_button(&format!("octave-playlist-{}", self.id), &total);
            let menu = writes
                .then(|| crate::components::collection_menu::playlist_menu(&detail.playlist, cx))
                .flatten();
            div()
                .flex()
                .items_center()
                .gap(gpui::px(10.0))
                .children(share)
                .children(heart)
                .children(crate::components::enrich_toggle::enrich_toggle(&self.id, cx))
                .children(keep)
                .children(import)
                .children(add_all)
                .children(menu)
                .into_any_element()
        });
        let header = collection_header(
            Header {
                id: SharedString::from(format!("octave-playlist-{}", self.id)),
                kicker: t!("music:playlist.kicker"),
                title: detail.playlist.name.clone(),
                artwork_url: None,
                artist: false,
                meta: Some(on_stage(|| {
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_x(gpui::px(6.0))
                        .child(count_and_duration(total.len(), Some(duration)))
                        .children(crate::components::kept_size::kept_size(
                            "playlist",
                            &format!("jf:{}", self.id),
                            &total,
                            cx,
                        ))
                        .into_any_element()
                })),
                can_play: !tracks.is_empty(),
                emblem: None,
                mosaic: detail.playlist.cover_urls(),
                description: detail.playlist.description.clone(),
                extra: Some(extra),
            },
            move |cx| actions::play_list(&play, 0, Some(play_context.clone()), cx),
            move |cx| actions::play_shuffled(&shuffle, shuffle_context.clone(), cx),
            window,
            cx,
        );
        let body = if total.is_empty() {
            // Rien encore : chercher de la musique, ou y importer un album (`ImportIntoButton variant="pill"`).
            crate::components::empty::empty(
                Some(tentacle_gpui_kit::icons::Icon::Playlist),
                t!("music:playlist.empty"),
                detail.playlist.editable.then(|| t!("music:views.playlistEmptyHint")),
                [crate::components::empty::EmptyAction::find_music()]
                    .into_iter()
                    .chain(super::import_entry::into_action(&detail.playlist))
                    .collect(),
            )
            .into_any_element()
        } else if tracks.is_empty() {
            no_match(&context, self.search.as_ref().expect("créé plus haut"))
        } else {
            // Glisser un titre à sa place (`useListOrder` : `reorder` dès que le serveur sait l'ordre des listes, sans
            // recherche ni filtre). L'ordre du compte change toujours ; celui de Jellyfin seulement pour une playlist
            // modifiable, à soi (une playlist partagée garde l'ordre de chacun). Suggestions d'Enrichir et titres en
            // attente ne coupent plus le geste (retour de Damien du 06/12) : `row_drag_plan`.
            let reorder = (can_drag && tentacle_gpui_kit::cards::shared::feature_available(cx, "octave.listOrder"))
                .then(|| {
                    std::rc::Rc::new(crate::components::row_drag::Reorder {
                        playlist: self.id.clone(),
                        entries: entries.iter().map(|entry| entry.entry_id.clone()).collect(),
                        keys: entries.iter().map(|entry| entry.track.key.clone()).collect(),
                        writes_jellyfin: detail.playlist.editable && !detail.playlist.shared(),
                    })
                });
            // Sous le dernier titre, à part : « Suggestions pour la suite » (la liste entière seulement).
            let next = whole.then(|| self.suggestions.render(&tracks, reorder.is_some(), window, cx));
            let list = track_list(
                &format!("octave-playlist-{}", self.id),
                &tracks,
                &context,
                ListShape {
                    row: RowShape {
                        artwork: true,
                        album: true,
                    },
                    header: true,
                    reorder,
                    removable: detail.playlist.editable.then(|| {
                        std::rc::Rc::new(Removable {
                            playlist: self.id.clone(),
                            name: detail.playlist.name.clone(),
                            entries: entries.iter().map(|entry| entry.entry_id.clone()).collect(),
                        })
                    }),
                    ..ListShape::default()
                },
                window,
                cx,
            );
            div().child(list).children(next).into_any_element()
        };
        div()
            .pb_10()
            .child(header)
            .child(after().children(bar.filter(|_| !total.is_empty())).child(body))
            .into_any_element()
    }
}
