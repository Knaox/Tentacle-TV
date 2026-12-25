//! LE RAYON des épisodes à l'écran : ses saisons, ses cartes, et leurs gestes. Son état : `episodes.rs` ; ses mesures et
//! son dessin : `chrome/shelf`, `chrome/episode_card`, `chrome/season_strip`.

use std::time::Instant;

use gpui::{
    AnyElement, Context, Div, InteractiveElement, IntoElement, ParentElement, ScrollEvent, Styled, Window, div,
    prelude::*, px,
};
use tentacle_client::PlaybackEpisodesPanel;
use tentacle_gpui_kit::rail::scroll::ScrollSide;
use tentacle_gpui_kit::wheel::HorizontalTrack;
use tentacle_gpui_kit::{bench, motion, t, theme};

use super::PlayerStage;
use super::episodes::WAITING;
use super::episodes_band::{note, title};
use crate::chrome::View;
use crate::chrome::edge_arrows::{self, Click, Frame};
use crate::chrome::episode_card::{Extra, episode_card, ghost, numbered, overflows};
use crate::chrome::shelf::{HEAD_GAP, Shelf};
use crate::chrome::tokens::{INLINE, panel_bottom};

/// Le rayon monte d'autant en paraissant.
const RISE: f32 = 26.0;
/// L'anneau de l'épisode en cours déborde de sa carte : la bande lui laisse sa place, en haut comme en bas.
const RING_ROOM: f32 = 6.0;

impl PlayerStage {
    /// Le rayon, à `level` de son entrée (0 : parti, 1 : posé).
    pub(super) fn episodes_shelf(
        &mut self,
        view: &View,
        level: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let shelf = Shelf::of(view.size);
        self.place_shelf(shelf, window);
        let loaded = self.episodes.loaded.clone();
        let head = match &loaded {
            Some(loaded) if loaded.seasons.len() > 1 => self.season_band(loaded, window, cx),
            // Une seule saison : son nom, sans rien à choisir.
            Some(loaded) => title(loaded.seasons.first().map(|season| season.name.clone())),
            None => title(None),
        };
        let cards = match &loaded {
            Some(loaded) if loaded.episodes.is_empty() => note(t!("player:noEpisodes")),
            Some(loaded) => self.cards(view, shelf, loaded, window, cx),
            // Pas encore lu (ou refusé) : leurs places, jamais une erreur sur la vidéo.
            None => div()
                .flex()
                .gap(px(crate::chrome::shelf::GAP))
                .pl(INLINE)
                .children((0..12).map(|_| ghost(shelf))),
        };
        div()
            .absolute()
            .left_0()
            .right_0()
            .bottom(panel_bottom() - px(RISE * (1.0 - level)))
            .h(px(shelf.height()))
            .opacity(level)
            .occlude()
            .on_scroll(cx.listener(move |stage, event: &ScrollEvent, window, cx| {
                stage.wheel_shelf(event, shelf, window, cx);
            }))
            .child(head)
            .child(
                div()
                    .relative()
                    .mt(px(HEAD_GAP))
                    .h(px(shelf.card_height()))
                    .child(cards),
            )
            .children(bench::probe("player.shelf"))
            .into_any_element()
    }

    /// La saison d'avant, qui s'en va sous la nouvelle : des images, plus des boutons.
    fn leaving_cards(
        &mut self,
        shelf: Shelf,
        now: Instant,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let Some((opacity, aside)) = self.episodes.departure(now) else {
            self.episodes.leaving = None;
            return None;
        };
        let (panel, scrolled, seen) = self.episodes.leaving.clone()?;
        window.request_animation_frame();
        let cards = shelf.seen(scrolled, panel.episodes.len()).map(|rank| {
            let episode = &panel.episodes[rank];
            let extra = Extra {
                picture: self.episodes.pictures.get(&episode.item_id).cloned(),
                ..Extra::default()
            };
            let (card, _) = episode_card(episode, extra, shelf, window, cx);
            card.absolute()
                .top(px(RING_ROOM))
                .left(px(shelf.left(rank) - scrolled + aside))
        });
        Some(div().absolute().inset_0().opacity(opacity * seen).children(cards))
    }

    /// Les cartes qu'on voit, à leur place dans la bande.
    fn cards(
        &mut self,
        view: &View,
        shelf: Shelf,
        loaded: &PlaybackEpisodesPanel,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let count = loaded.episodes.len();
        let scrolled = -f32::from(self.episodes.list.offset().x);
        let now = Instant::now();
        let scrub = self.chrome.scrub.map(|(fraction, _)| fraction);
        let first = shelf.seen(scrolled + 120.0, count).start;
        let mut band = div().relative().flex_none().w(px(shelf.length(count))).h_full();
        for rank in shelf.seen(scrolled, count) {
            let episode = &loaded.episodes[rank];
            let (item, playing) = (episode.item_id.clone(), episode.playing);
            let told = self.episodes.told.as_deref() == Some(item.as_str());
            let summary = self.episodes.summaries.get(&item).cloned().flatten();
            let extra = Extra {
                picture: self.episodes.pictures.get(&item).cloned(),
                live: Self::live_part(view, scrub).filter(|_| playing),
                told: motion::transition(
                    gpui::SharedString::from(format!("player-told-{item}")),
                    told && (summary.is_some() || overflows(&numbered(episode), shelf)),
                    theme::DURATION_HOVER,
                    theme::ease_css(),
                    window,
                    cx,
                ),
                summary,
            };
            let (card, track) = episode_card(episode, extra, shelf, window, cx);
            let (seen, aside, moves) = self.episodes.entrance(rank.saturating_sub(first), now);
            if moves {
                window.request_animation_frame();
            }
            let chosen = item.clone();
            band = band.child(
                card.absolute()
                    .top_0()
                    .left(px(shelf.left(rank) + aside))
                    .opacity(seen)
                    .on_hover(cx.listener(move |stage, hovered: &bool, window, cx| {
                        track(hovered, window, cx);
                        stage.aim_episode(&item, playing, *hovered, cx);
                    }))
                    .on_click(cx.listener(move |stage, _, _, cx| stage.choose_episode(chosen.clone(), playing, cx))),
            );
        }
        let track = div()
            .id("player-episodes-list")
            .size_full()
            .flex()
            .py(px(RING_ROOM))
            .horizontal_track()
            .track_scroll(&self.episodes.list)
            .child(band);
        // Au milieu des images, pas des cartes.
        let frame = Frame {
            band: self.episodes.list.clone(),
            top: RING_ROOM,
            height: shelf.picture(),
        };
        let hover = edge_arrows::CARDS.hover(frame, window, cx);
        let stage = cx.entity().downgrade();
        let go = |side: ScrollSide| -> Click {
            let stage = stage.clone();
            let by = match side {
                ScrollSide::Left => -shelf.stride(),
                ScrollSide::Right => shelf.stride(),
            };
            Box::new(move |_, _, cx| {
                let _ = stage.update(cx, |stage, cx| stage.glide_shelf(by, shelf, cx));
            })
        };
        let sides = edge_arrows::CARDS.draw(&hover, (scrolled, shelf.reach(count)), window, cx, go);
        let waits = motion::transition(
            "player-cards-wait",
            self.episodes.waiting,
            theme::DURATION_HOVER,
            theme::ease_css(),
            window,
            cx,
        );
        // Arrivée, la saison entre à pleine lumière : c'est l'ancienne qui s'en va de là où elle était.
        let seen = if self.episodes.waiting {
            motion::mix(1.0, WAITING, waits)
        } else {
            1.0
        };
        let leaving = self.leaving_cards(shelf, now, window, cx);
        div().size_full().child(
            div()
                .id("player-cards-zone")
                .absolute()
                .left_0()
                .right_0()
                .top(px(-RING_ROOM))
                .bottom(px(-RING_ROOM))
                .on_hover(hover.track)
                .children(leaving)
                .child(div().absolute().inset_0().opacity(seen).child(track))
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .top(px(RING_ROOM))
                        .h(px(shelf.picture()))
                        .children(sides),
                ),
        )
    }
}
