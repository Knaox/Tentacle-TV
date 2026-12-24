//! Une playlist — `views/PlaylistView.tsx` : la tête (sa mosaïque, « Playlist », son nom, sa
//! description, « n titres · durée »), puis ses titres (pochette, album, en-tête de colonnes).

use std::rc::Rc;
use std::time::Duration;

use gpui::{Context, IntoElement, Render, SharedString, Window, div, prelude::*};
use tentacle_gpui_kit::engine::{Loadable, QueryKey, Refused, Resource};
use tentacle_gpui_kit::{components, engine, t};

use crate::components::collection_header::{Header, art_side, collection_header};
use crate::components::count_and_duration;
use crate::components::list_arrange::{Arranged, ListSearch, arrange, no_match};
use crate::components::scene::{after, on_stage, plain};
use crate::components::track_list::{ListShape, track_list};
use crate::components::track_row::RowShape;
use crate::data::{models::PlaylistDetail, music};
use crate::player::actions;

use super::playlist_shown::{Memo, Source};

const FRESH: Duration = Duration::from_secs(30);

pub struct PlaylistView {
    id: String,
    detail: Resource<Rc<PlaylistDetail>>,
    /// Ce qui se tire de la réponse, refait quand elle change (pas à chaque rendu).
    memo: Memo,
    /// « Chercher dans la liste » (créé au premier rendu : il veut la fenêtre).
    search: Option<ListSearch>,
    /// « Suggestions pour la suite », sous le dernier titre (S1205).
    pub(super) suggestions: super::playlist_suggestions::PageSuggestions,
    _entries: gpui::Subscription,
    _enrich: gpui::Subscription,
}

async fn load(client: tentacle_client::Client, id: String) -> Result<Rc<PlaylistDetail>, Refused> {
    use crate::data::playlist_pending::{merge_pending, read_pending};
    // Les attentes de l'extension D'ABORD (M-19) : une attente close entre les deux lectures a déjà son entrée.
    let pending = read_pending(&client).await;
    let detail = music::playlist(client.clone(), id.clone())
        .await
        .map_err(Refused::new)?;
    // Ce que l'extension de musique tient encore pour cette playlist, à sa place (`mergePlaylist`).
    Ok(merge_pending(&client, &id, detail, pending).await.into())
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
            memo: Memo::default(),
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
        let whole = self.memo.whole(&detail);
        // « Enrichir » agit sur la LISTE : il vit avec ses outils, pas parmi les gestes de la tête. Sans outils (un
        // serveur qui ne range pas les listes, une playlist vide), il a sa ligne.
        let enrich = crate::components::enrich_toggle::enrich_toggle(&self.id, cx);
        let ranged = crate::data::list_view::capable(cx) && !whole.tracks.is_empty();
        let (tools, alone) = if ranged { (enrich, None) } else { (None, enrich) };
        let arranged = arrange(&context, &whole.rows, detail.playlist.shared(), search, tools, cx);
        let (told, bar, can_drag) = match arranged {
            Arranged::Natural => (None, None, true),
            Arranged::Waiting => {
                return div()
                    .child(plain().child(components::loading_state()))
                    .into_any_element();
            }
            Arranged::Ready {
                told, bar, can_drag, ..
            } => (Some(told), Some(bar), can_drag),
        };
        let source = Source {
            detail: detail.clone(),
            told,
            enrich: crate::data::enrich_gestures::state(&self.id, cx),
        };
        let shown = self.memo.shown(&self.id, source);
        let (total, tracks) = (&whole.tracks, &shown.tracks);
        // La rubrique des suggestions suit la playlist ENTIÈRE dans l'ordre affiché ; une liste filtrée n'en a pas.
        if shown.complete {
            self.suggestions.follow(tracks, cx);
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
                    tracks: total,
                },
                cx,
            )
        });
        // Les six gestes de la tête tiennent sur une rangée : à l'étroit, « Partager » devient un rond.
        let room = crate::components::scene::content_width(window, cx) - f32::from(art_side(true, window));
        let compact = room < 610.0;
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
                .then(|| crate::components::collection_float::share_button(&detail.playlist, compact, cx))
                .flatten();
            // Rares, ces deux gestes se lisent en toutes lettres dans « … », plutôt qu'en deux ronds de plus.
            let more = crate::components::add_all::add_all_line(total)
                .into_iter()
                .chain(
                    writes
                        .then(|| super::import_entry::into_line(&detail.playlist))
                        .flatten(),
                )
                .collect();
            let menu = crate::components::collection_menu::playlist_menu(&detail.playlist, writes, more, cx);
            [share, heart, keep, menu].into_iter().flatten().collect()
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
                        .child(count_and_duration(total.len(), Some(whole.duration)))
                        .children(crate::components::kept_size::kept_size(
                            "playlist",
                            &format!("jf:{}", self.id),
                            total,
                            cx,
                        ))
                        .into_any_element()
                })),
                can_play: !tracks.is_empty(),
                emblem: None,
                mosaic: detail.playlist.cover_urls(),
                color_from: whole.tracks.iter().find_map(|track| track.artwork_url.clone()),
                description: detail.playlist.description.clone(),
                extra,
            },
            move |cx| actions::play_list(&play, 0, Some(play_context.clone()), cx),
            move |cx| actions::play_shuffled(&shuffle, shuffle_context.clone(), cx),
            window,
            cx,
        );
        let body = if total.is_empty() {
            // Rien encore : chercher de la musique, ou y importer un album (`ImportIntoButton variant="pill"`).
            crate::components::empty::empty(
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
                .then(|| shown.reorder.clone());
            // Sous le dernier titre, à part : « Suggestions pour la suite » (la liste entière seulement).
            let next = shown
                .complete
                .then(|| self.suggestions.render(tracks, reorder.is_some(), window, cx));
            let list = track_list(
                &format!("octave-playlist-{}", self.id),
                tracks,
                &context,
                ListShape {
                    row: RowShape {
                        artwork: true,
                        album: true,
                    },
                    header: true,
                    reorder,
                    removable: shown.removable.clone(),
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
            .child(
                after()
                    .children(alone.map(|tools| div().pb(gpui::px(18.0)).flex().child(tools)))
                    .children(bar.filter(|_| !total.is_empty()))
                    .child(body),
            )
            .into_any_element()
    }
}
