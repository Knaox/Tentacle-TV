//! « Titres likés » — `views/LikedView.tsx` : la tête à l'EMBLÈME (le cœur plein sur la teinte
//! franche douce), « n titres · durée », puis la liste ENTIÈRE (pochette, album, en-tête de colonnes).

use std::rc::Rc;
use std::time::Duration;

use gpui::{Context, IntoElement, Render, SharedString, Window, div, prelude::*};
use serde_json::json;
use tentacle_gpui_kit::engine::{Loadable, QueryKey, Refused, Resource};
use tentacle_gpui_kit::icons::Icon;
use tentacle_gpui_kit::{components, t};

use crate::components::collection_header::{Header, collection_header};
use crate::components::count_and_duration;
use crate::components::list_arrange::{Arranged, ListSearch, arrange, no_match};
use crate::components::track_list::{ListShape, track_list};
use crate::components::track_row::RowShape;
use crate::data::list_view::{self, Rows};
use crate::data::{door, models::Track, music};
use crate::player::actions;

const FRESH: Duration = Duration::from_secs(30);

pub struct LikedView {
    liked: Resource<Rc<[Track]>>,
    /// Les rangées de la règle du tri, pour cette réponse (refaites quand elle change).
    rows: (Rc<[Track]>, Rc<Rows>),
    /// « Chercher dans la liste » (créé au premier rendu : il veut la fenêtre).
    search: Option<ListSearch>,
}

/// La liste des likés pour la préférence du compte.
const KEY: &str = "liked";

/// Au plus ce nombre de pages de 200 (une borne : jamais une boucle sans fin sur un curseur qui revient).
const MAX_PAGES: usize = 50;

/// TOUS les titres likés, page après page (`useWholeLiked` : la liste entière avant la première rangée,
/// jamais une liste qui se complète sous les yeux) — puis ceux qu'on vient d'aimer chez l'extension de musique.
async fn load(client: tentacle_client::Client) -> Result<Rc<[Track]>, Refused> {
    let (mut tracks, mut cursor) = music::liked(client.clone(), None).await.map_err(Refused::new)?;
    for _ in 1..MAX_PAGES {
        let Some(next) = cursor.take() else { break };
        let (page, after) = music::liked(client.clone(), Some(next)).await.map_err(Refused::new)?;
        tracks.extend(page);
        cursor = after;
    }
    Ok(with_pending(&client, tracks).await.into())
}

/// Les attentes de l'extension de musique (`usePendingMusic`) mêlées par le moteur (`mergeLiked`) : en tête, cœur
/// plein, « en attente », jamais en double. Sans extension, ou sans attente : la liste telle quelle.
async fn with_pending(client: &tentacle_client::Client, tracks: Vec<Track>) -> Vec<Track> {
    let pending = door::ask(client, json!({ "type": "extension", "call": "pending" }))
        .await
        .unwrap_or_default();
    let Some(items) = pending["items"].as_array().filter(|items| !items.is_empty()) else {
        return tracks;
    };
    let liked: Vec<serde_json::Value> = tracks.iter().map(|track| track.raw.clone()).collect();
    let ask = json!({ "type": "page", "op": "mergeLiked", "liked": liked, "pending": items });
    match door::ask(client, ask).await {
        Ok(told) if told["likedRows"].is_array() => told["likedRows"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|row| Track::from_value(&row["track"]))
            .collect(),
        _ => tracks,
    }
}

impl LikedView {
    /// « Réessayer » : redemande, en gardant l'échec affiché jusqu'à la réponse (`refetch`).
    fn retry(&mut self, cx: &mut Context<Self>) {
        self.liked.reload(cx, |view| &mut view.liked, load);
    }

    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            liked: Resource::cached(
                cx,
                QueryKey::new("octave.liked", &()),
                FRESH,
                |view| &mut view.liked,
                load,
            ),
            rows: Default::default(),
            search: None,
        }
    }
}

impl Render for LikedView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let all = self.liked.get().cloned().unwrap_or_default();
        let duration: f64 = all.iter().filter_map(|track| track.duration_ms).sum();
        // L'ordre du compte (`useListOrder`) : trié, filtré, cherché ; la lecture suit l'ordre AFFICHÉ.
        let search = self.search.get_or_insert_with(|| ListSearch::new(KEY, window, cx));
        if !Rc::ptr_eq(&self.rows.0, &all) {
            let rows: Rows = all.iter().map(|track| list_view::row(track, None)).collect();
            self.rows = (all.clone(), rows.into());
        }
        let (tracks, bar, waiting) = match arrange(KEY, &self.rows.1, false, search, window, cx) {
            Arranged::Natural => (all.clone(), None, false),
            Arranged::Waiting => (Rc::default(), None, !all.is_empty()),
            Arranged::Ready { order, bar, .. } => (
                order.into_iter().map(|at| all[at].clone()).collect(),
                (!all.is_empty()).then_some(bar),
                false,
            ),
        };
        let meta = self.liked.get().map(|_| {
            div()
                .child(count_and_duration(all.len(), Some(duration)))
                .into_any_element()
        });
        let (play, shuffle) = (tracks.clone(), tracks.clone());
        let header = collection_header(
            Header {
                id: SharedString::from("octave-liked"),
                kicker: t!("music:liked.kicker"),
                title: t!("music:liked.title"),
                artwork_url: None,
                round: false,
                meta,
                can_play: !all.is_empty(),
                emblem: Some(Icon::HeartFill),
                sub: false,
                mosaic: Vec::new(),
                description: None,
                extra: None,
            },
            move |cx| actions::play_list(&play, 0, Some("liked".to_owned()), cx),
            move |cx| actions::play_shuffled(&shuffle, "liked".to_owned(), cx),
            cx,
        );
        let body = match self.liked.state() {
            Loadable::Loading => components::loading_state().into_any_element(),
            Loadable::Failed(_) => {
                crate::components::empty::error(t!("music:common.error"), cx.listener(|view, _, _, cx| view.retry(cx)))
                    .into_any_element()
            }
            Loadable::Ready(list) if list.is_empty() => crate::components::empty::empty(
                Some(tentacle_gpui_kit::icons::Icon::Heart),
                t!("music:views.likedEmptyTitle"),
                Some(t!("music:liked.empty")),
                vec![crate::components::empty::EmptyAction::find_music()],
            )
            .into_any_element(),
            Loadable::Ready(_) if waiting => components::loading_state().into_any_element(),
            Loadable::Ready(_) if tracks.is_empty() => no_match(KEY, self.search.as_ref().expect("créé plus haut")),
            Loadable::Ready(_) => track_list(
                "octave-liked",
                &tracks,
                "liked",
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
            .into_any_element(),
        };
        div()
            .pb_10()
            .child(header)
            .child(div().px_6().children(bar).child(body))
    }
}
