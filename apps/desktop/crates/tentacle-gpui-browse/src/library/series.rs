//! LA SCÈNE DE « SÉRIES » : la série en cours, sa saison en rubans bout à bout — les épisodes vus, celui où
//! l'on en est, le suivant. Rien en cours : une série tirée au sort (la bannière d'avant, une heure la même).
//! Elle s'efface dès qu'on cherche, qu'on filtre ou qu'on tire un titre au hasard.
use std::time::Duration;

use gpui::{AnyElement, App, ClickEvent, Context, Div, Window, div, prelude::*, px, relative};
use tentacle_client::{
    CardModel, Client, HomeRowKind, LibraryAnswer, LibraryBrowseState, LibraryIntent, MediaItem, RemoteDataAnswer,
    RemoteDataIntent,
};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant};
use tentacle_gpui_kit::engine::Refused;
use tentacle_gpui_kit::ribbon::{Ribbon, RibbonLook, RibbonSource};
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, arrival, route, t};

use super::LibraryPage;
use super::stage::{Stage, length, stage};
use crate::ask;

/// Où l'on en est bouge à chaque lecture : la scène se relit au retour.
pub(super) const FRESH: Duration = Duration::from_secs(5);
/// Les épisodes montrés, celui où l'on en est compris.
const SHOWN: usize = 4;

/// Un épisode de la saison en cours, ce que son ruban montre.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Segment {
    id: String,
    title: String,
    image: Option<String>,
    minutes: f32,
    /// La part vue, 0 à 1 ; vu : 1.
    seen: f32,
    current: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SeriesNow {
    pub card: CardModel,
    /// Vide : la série n'est pas commencée.
    pub segments: Vec<Segment>,
}

/// Les épisodes à montrer autour du rang `at` : deux avant lui, un après, `SHOWN` si la saison les a. PUR.
fn window_around(count: usize, at: usize) -> std::ops::Range<usize> {
    let from = at.saturating_sub(SHOWN - 2).min(count.saturating_sub(SHOWN));
    from..(from + SHOWN).min(count)
}

async fn episodes(client: &Client, episode_id: String) -> Option<Vec<MediaItem>> {
    let data = |intent| async move {
        match client.ask(LibraryIntent::RemoteData(intent)).await.ok()? {
            LibraryAnswer::RemoteData(answer) => Some(answer),
            _ => None,
        }
    };
    let RemoteDataAnswer::Item(episode) = data(RemoteDataIntent::Item { item_id: episode_id }).await? else {
        return None;
    };
    let (series_id, season_id) = (episode.series_id.clone()?, episode.season_id.clone()?);
    let intent = RemoteDataIntent::SeasonEpisodes {
        series_id,
        season_id,
        detail: None,
    };
    match data(intent).await? {
        RemoteDataAnswer::SeasonEpisodes(items) => Some(items),
        _ => None,
    }
}

async fn segments(client: &Client, current: String) -> Option<Vec<Segment>> {
    let items = episodes(client, current.clone()).await?;
    let at = items.iter().position(|item| item.id == current)?;
    let shown = items[window_around(items.len(), at)].to_vec();
    let cards = ask::card_models(client, shown).await.ok()?;
    let segment = |card: CardModel| {
        let item = &card.item;
        let watched = item.user_data.as_ref().is_some_and(|data| data.played == Some(true));
        let number = item
            .index_number
            .map(|number| format!("{number}. "))
            .unwrap_or_default();
        Segment {
            title: format!("{number}{}", item.name),
            image: card.banner_url.clone().or_else(|| card.poster_url.clone()),
            minutes: item
                .run_time_ticks
                .map_or(40.0, |ticks| ticks as f32 / 600_000_000.0)
                .max(1.0),
            seen: if watched {
                1.0
            } else {
                (card.progress_percent / 100.0) as f32
            },
            current: item.id == current,
            id: item.id.clone(),
        }
    };
    Some(cards.into_iter().map(segment).collect())
}

/// Combien de séries commencées on regarde avant de tirer au sort.
const CANDIDATES: usize = 6;

/// Les épisodes où l'on en est, toutes bibliothèques confondues : les reprises, puis les prochains ; un par série.
async fn going_on(client: &Client) -> Vec<CardModel> {
    let mut found: Vec<CardModel> = Vec::new();
    for row in [HomeRowKind::Resume, HomeRowKind::NextUp] {
        let cards = ask::home_row_cards(client.clone(), row, None).await.unwrap_or_default();
        for card in cards.into_iter().filter(|card| card.item.r#type == "Episode") {
            if card.item.series_id.is_some() && found.iter().all(|known| known.item.series_id != card.item.series_id) {
                found.push(card);
            }
        }
    }
    found.truncate(CANDIDATES);
    found
}

/// Cette série est-elle de cette bibliothèque ? Jellyfin ne dit pas d'où vient un épisode : on y cherche son nom.
async fn lives_here(client: &Client, library: &str, episode: &CardModel) -> bool {
    let state = LibraryBrowseState {
        search: episode.item.series_name.clone().unwrap_or_default(),
        ..LibraryBrowseState::default()
    };
    let page = ask::library_page_cards(client.clone(), library.to_owned(), state, 0).await;
    page.is_ok_and(|page| {
        page.cards
            .iter()
            .any(|card| Some(&card.item.id) == episode.item.series_id.as_ref())
    })
}

/// La carte entière d'un titre (les cartes d'une grille n'ont ni logo ni résumé).
async fn whole(client: &Client, id: String) -> Option<CardModel> {
    ask::cards_by_ids(client, vec![id]).await.ok()?.into_iter().next()
}

/// La série en cours de cette bibliothèque, sinon une série tirée au sort.
pub(crate) async fn series_now(client: Client, library: String) -> Result<Option<SeriesNow>, Refused> {
    for episode in going_on(&client).await {
        if !lives_here(&client, &library, &episode).await {
            continue;
        }
        let series = episode.item.series_id.clone().unwrap_or_default();
        if let Some(card) = whole(&client, series).await {
            let segments = segments(&client, episode.item.id.clone()).await.unwrap_or_default();
            return Ok(Some(SeriesNow { card, segments }));
        }
    }
    let Some(drawn) = ask::library_banner(client.clone(), library).await? else {
        return Ok(None);
    };
    let card = whole(&client, drawn.item.id.clone()).await.unwrap_or(drawn);
    Ok(Some(SeriesNow {
        card,
        segments: Vec::new(),
    }))
}

/// Un épisode : son ruban, son nom, où l'on en est. Un clic le lance.
fn segment_view(segment: &Segment, share: f32) -> impl IntoElement + use<> {
    let p = theme::palette();
    let left = (segment.minutes * (1.0 - segment.seen)).round() as i64;
    let state = if segment.seen >= 1.0 {
        t!("mue:library.seen")
    } else if segment.seen > 0.0 {
        let time = length(left.max(1) * 600_000_000).unwrap_or_default();
        t!("mue:scene.left", time = time)
    } else {
        length((segment.minutes.round() as i64) * 600_000_000).unwrap_or_default()
    };
    let ribbon = Ribbon::new(RibbonSource::new(&segment.id, segment.image.as_deref()))
        .look(RibbonLook::Thick)
        .progress(segment.seen);
    let target = segment.id.clone();
    div()
        .id(gpui::SharedString::from(format!("library.series.{}", segment.id)))
        .w(relative(share))
        .min_w_0()
        .cursor_pointer()
        .on_click(move |_: &ClickEvent, _, cx| {
            cx.stop_propagation();
            route::navigate(format!("/watch/{target}").as_str(), cx);
        })
        .child(ribbon)
        .child(
            div()
                .mt(px(9.0))
                .pr(px(12.0))
                .flex()
                .justify_between()
                .gap(px(10.0))
                .text_size(px(14.0))
                .line_height(px(20.0))
                .font_weight(WEIGHT_SEMIBOLD)
                .child(div().min_w_0().truncate().child(segment.title.clone()))
                .child(div().flex_none().text_color(p.text_tertiary).child(state)),
        )
}

fn season(segments: &[Segment]) -> Div {
    let whole: f32 = segments.iter().map(|segment| segment.minutes).sum();
    let views = segments
        .iter()
        .map(|segment| segment_view(segment, segment.minutes / whole.max(1.0)));
    div().mt(px(18.0)).flex().gap(px(6.0)).children(views)
}

impl LibraryPage {
    /// La scène de la série en cours ; rien dans une bibliothèque de films, ni sous un filtre.
    pub(super) fn series_stage(&self, width: f32, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let now = self.series_shown()?;
        let open = now.card.clone();
        let current = now.segments.iter().find(|segment| segment.current);
        let (resume, watch) = (current.is_some_and(|s| s.seen > 0.0), current.map(|s| s.id.clone()));
        let actions = move |_: &mut Window, _: &mut App| {
            let target = watch?;
            let label = if resume { t!("common:resume") } else { t!("common:play") };
            let play = Button::new("library.series.play", label)
                .variant(ButtonVariant::Play)
                .size(ButtonSize::Large)
                .icon(Icon::PlayFill)
                .on_click(move |_, _, cx| {
                    cx.stop_propagation();
                    route::navigate(format!("/watch/{target}").as_str(), cx);
                });
            Some(div().mt(px(18.0)).flex().child(play).into_any_element())
        };
        let segments = now.segments.clone();
        let foot =
            move |_: &mut Window, _: &mut App| (!segments.is_empty()).then(|| season(&segments).into_any_element());
        let scene = Stage {
            id: "library.series",
            card: &now.card,
            kicker: None,
            words: now.segments.is_empty(),
            width,
        };
        let view = stage(&scene, actions, foot, || None, window, cx);
        // Toute la scène ouvre la fiche ; ses boutons et ses épisodes gardent leur clic.
        let whole = div().id("library.series.open").cursor_pointer().child(view);
        let whole = whole.on_click(move |_, _, cx| {
            arrival::hand_over(cx, &open.item.id, open.clone());
            route::navigate(format!("/media/{}", open.item.id).as_str(), cx);
        });
        Some(whole.into_any_element())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_season_shows_where_one_is_and_what_comes_next() {
        assert_eq!(window_around(3, 2), 0..3);
        assert_eq!(window_around(10, 0), 0..4);
        assert_eq!(window_around(10, 5), 3..7);
        assert_eq!(window_around(10, 9), 6..10);
        assert_eq!(window_around(0, 0), 0..0);
    }
}
