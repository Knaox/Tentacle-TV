//! LA SALLE AVANT QU'ON CHOISISSE : des titres que le groupe pourrait prendre — ce qu'on a commencé, sa liste, ce que
//! l'accueil met en avant. L'un d'eux est à l'écran et éclaire la salle ; sans qu'on y touche, un autre prend sa
//! place toutes les huit secondes ; le pointeur sur une vignette la met à l'écran. Un clic le choisit.
use std::time::Duration;

use gpui::{
    AnyElement, App, Context, Div, InteractiveElement, IntoElement, ParentElement, Pixels, SharedString,
    StatefulInteractiveElement, Styled, Task, div, prelude::FluentBuilder, px, size,
};
use tentacle_client::{
    CardImageSizes, CardModel, CardsAnswerRemote, CardsIntentRemote, Client, HomeRowKind, LibraryAnswer, LibraryIntent,
    Refused,
};
use tentacle_gpui_kit::images::{ImageBox, Placeholder};
use tentacle_gpui_kit::{bench, device, t, theme, title_logo};

use super::HallPage;
use super::program::{self, Program};

/// D'où vient l'idée.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    Started,
    Listed,
    Featured,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Idea {
    pub item_id: String,
    pub why: Why,
    pub program: Program,
    thumb: Option<String>,
}

/// Combien d'idées, et combien de chaque rangée au plus.
const KEPT: usize = 8;
const ROWS: [(HomeRowKind, Why, usize); 3] = [
    (HomeRowKind::Resume, Why::Started, 4),
    (HomeRowKind::Watchlist, Why::Listed, 4),
    (HomeRowKind::Featured, Why::Featured, 6),
];
const IMAGES: CardImageSizes = CardImageSizes {
    poster_height: 300,
    banner_height: 260,
    logo_height: title_logo::FILE_HEIGHT,
    quality: Some(85),
};
/// Une idée reste à l'écran.
const HOLD: Duration = Duration::from_secs(8);
const GAP: f32 = 12.0;
const TILE_MIN: f32 = 150.0;

/// La même œuvre : un épisode compte pour sa série.
fn work(card: &CardModel) -> &str {
    card.item.series_id.as_deref().unwrap_or(&card.item.id)
}

/// Les cartes gardées, dans l'ordre des rangées : une œuvre n'y est qu'une fois, et chacune a une image. PUR.
fn keep(rows: Vec<(Why, usize, Vec<CardModel>)>) -> Vec<(Why, CardModel)> {
    let mut kept: Vec<(Why, CardModel)> = Vec::new();
    for (why, most, cards) in rows {
        let mut taken = 0;
        for card in cards {
            let known = kept.iter().any(|(_, seen)| work(seen) == work(&card));
            if taken < most && kept.len() < KEPT && !known && card.banner_url.is_some() {
                taken += 1;
                kept.push((why, card));
            }
        }
    }
    kept
}

async fn row(client: &Client, row: HomeRowKind) -> Vec<CardModel> {
    let intent = CardsIntentRemote::HomeRowCards {
        row,
        parent_id: None,
        collection_type: None,
        data_saver: None,
        image_sizes: Some(IMAGES),
    };
    match client.ask(LibraryIntent::RemoteCards(intent)).await {
        Ok(LibraryAnswer::RemoteCards(CardsAnswerRemote::HomeRowCards(cards))) => cards,
        // Une rangée qui ne répond pas : les autres suffisent.
        _ => Vec::new(),
    }
}

pub async fn load(client: Client) -> Result<Vec<Idea>, Refused> {
    let mut rows = Vec::new();
    for (kind, why, most) in ROWS {
        rows.push((why, most, row(&client, kind).await));
    }
    let mut ideas = Vec::new();
    for (why, card) in keep(rows) {
        let program = program::of(&client, &card.item).await;
        ideas.push(Idea {
            item_id: card.item.id.clone(),
            why,
            program,
            thumb: card.banner_url,
        });
    }
    Ok(ideas)
}

/// Celle qui est à l'écran, celle qu'elle remplace, et la relève.
#[derive(Default)]
pub struct Turn {
    pub at: usize,
    pub before: Option<usize>,
    /// Monte à chaque changement : le fondu rejoue.
    pub serial: usize,
    held: bool,
    relay: Option<Task<()>>,
}

impl HallPage {
    pub(super) fn idea(&self) -> Option<&Idea> {
        self.ideas.get()?.get(self.turn.at)
    }

    fn show_idea(&mut self, at: usize, cx: &mut Context<Self>) {
        if at != self.turn.at {
            (self.turn.before, self.turn.at) = (Some(self.turn.at), at);
            self.turn.serial += 1;
            cx.notify();
        }
    }

    /// La relève tourne tant que la salle attend un titre, et s'arrête dès qu'elle en a un.
    pub(super) fn relay_ideas(&mut self, waiting: bool, cx: &mut Context<Self>) {
        if !waiting || device::reduced_motion() {
            self.turn.relay = None;
            return;
        }
        if self.turn.relay.is_some() {
            return;
        }
        self.turn.relay = Some(cx.spawn(async move |page, cx| {
            loop {
                cx.background_executor().timer(HOLD).await;
                let alive = page.update(cx, |page, cx| {
                    let count = page.ideas.get().map_or(0, Vec::len);
                    if count > 1 && !page.turn.held && cx.active_window().is_some() {
                        page.show_idea((page.turn.at + 1) % count, cx);
                    }
                });
                if alive.is_err() {
                    return;
                }
            }
        }));
    }

    /// Les vignettes, autant qu'il en tient ; `take(titre)` : le clic.
    pub(super) fn tiles<F>(&self, wide: Pixels, cx: &mut Context<Self>, take: impl Fn(String) -> F) -> Option<Div>
    where
        F: Fn(&gpui::ClickEvent, &mut gpui::Window, &mut App) + 'static,
    {
        let ideas = self.ideas.get().filter(|ideas| !ideas.is_empty())?;
        let room = f32::from(wide);
        let fits = (((room + GAP) / (TILE_MIN + GAP)) as usize)
            .clamp(2, KEPT)
            .min(ideas.len());
        let width = ((room - GAP * (fits - 1) as f32) / fits as f32).min(210.0).floor();
        // Celle de l'écran reste parmi les vignettes : elles avancent avec elle.
        let first = (self.turn.at + 1).saturating_sub(fits);
        let tiles: Vec<AnyElement> = ideas
            .iter()
            .enumerate()
            .skip(first)
            .take(fits)
            .map(|(rank, idea)| self.tile(rank, idea, width, take(idea.item_id.clone()), cx))
            .collect();
        Some(div().flex().gap(px(GAP)).children(tiles))
    }

    fn tile(
        &self,
        rank: usize,
        idea: &Idea,
        width: f32,
        take: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut App) + 'static,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = theme::palette();
        let shown = rank == self.turn.at;
        let height = (width * 9.0 / 16.0).round();
        let why = match idea.why {
            Why::Started => t!("watchTogether:ideaStarted"),
            Why::Listed => t!("watchTogether:ideaListed"),
            Why::Featured => t!("watchTogether:ideaFeatured"),
        };
        let url = idea.thumb.clone();
        let picture = div()
            .relative()
            .w(px(width))
            .h(px(height))
            .rounded(theme::RADIUS_LG)
            .bg(p.fill_medium)
            .child(
                ImageBox::new(SharedString::from(format!("wt-idea-{}", idea.item_id)), url)
                    .display_size(size(px(width), px(height)))
                    .rounded(theme::RADIUS_LG)
                    .placeholder(Placeholder::None),
            )
            .when(shown, |picture| {
                picture.child(
                    div()
                        .absolute()
                        .inset(px(-4.0))
                        .rounded(theme::RADIUS_LG + px(4.0))
                        .border_2()
                        .border_color(p.text_primary),
                )
            });
        div()
            .id(SharedString::from(format!("wt-idea-tile-{}", idea.item_id)))
            .children(bench::probe(format!("wt.idea.{rank}")))
            .w(px(width))
            .flex_none()
            .cursor_pointer()
            .active(|style| style.opacity(0.85))
            .child(picture)
            .child(
                div()
                    .mt(px(10.0))
                    .truncate()
                    .text_size(px(13.5))
                    .line_height(px(18.0))
                    .font_weight(theme::WEIGHT_650)
                    .text_color(if shown { p.text_primary } else { p.text_secondary })
                    .child(idea.program.title.clone()),
            )
            .child(
                div()
                    .truncate()
                    .text_size(px(12.0))
                    .line_height(px(16.0))
                    .text_color(p.text_tertiary)
                    .child(why),
            )
            .on_hover(cx.listener(move |page, over: &bool, _, cx| {
                page.turn.held = *over;
                if *over {
                    page.show_idea(rank, cx);
                }
            }))
            .on_click(take)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn card(id: &str, series: Option<&str>, pictured: bool) -> CardModel {
        let mut item = json!({ "Id": id, "Name": id, "Type": if series.is_some() { "Episode" } else { "Movie" } });
        if let Some(series) = series {
            item["SeriesId"] = json!(series);
        }
        serde_json::from_value(json!({
            "key": id, "item": item, "markers": { "communityRating": null, "userScore": null, "statuses": [], "device": null }, "markersEmpty": true, "markerLabelParts": [], "listTargetId": id,
            "banner": null, "poster": null, "logo": null, "bannerUrl": pictured.then_some("http://j/i"),
            "posterUrl": null, "logoUrl": null, "bannerHaloUrl": null, "watchStatus": "unwatched",
            "progressPercent": 0.0, "qualityBadges": null, "latestCaption": null, "episodeCode": null, "detailQuery": ""
        }))
        .unwrap()
    }

    #[test]
    fn a_work_is_proposed_once_and_always_with_a_picture() {
        let kept = keep(vec![
            (
                Why::Started,
                2,
                vec![
                    card("e1", Some("s"), true),
                    card("a", None, true),
                    card("b", None, true),
                ],
            ),
            (
                Why::Listed,
                4,
                vec![card("s", None, true), card("nue", None, false), card("c", None, true)],
            ),
        ]);
        let ids: Vec<_> = kept.iter().map(|(why, card)| (*why, card.item.id.as_str())).collect();
        assert_eq!(ids, [(Why::Started, "e1"), (Why::Started, "a"), (Why::Listed, "c")]);
    }
}
