//! LE DÉFILEMENT du rayon des épisodes : la saison qui s'ouvre se pose sur l'épisode où l'on est, les flèches et la
//! molette mènent les images par un ressort — relancées en route, elles repartent d'où elles sont, à leur vitesse.

use std::time::Instant;

use gpui::{Context, ScrollDelta, ScrollEvent, Window, point, px, size};
use tentacle_client::PlaybackEpisodesPanel;
use tentacle_gpui_kit::motion::spring::{Clock, Spring, Sprung};
use tentacle_gpui_kit::{device, images, wheel};

use super::PlayerStage;
use crate::chrome::season_strip::reveal;
use crate::chrome::shelf::{Shelf, opening_rank};

/// Le défilement que mènent une flèche ou la molette.
const GLIDE: Spring = Spring::new(0.42, 1.0);

impl PlayerStage {
    /// Au rendu : la saison se pose sur l'épisode où l'on est — une fois —, son nom revient dans la bande, et un
    /// défilement en route avance.
    pub(super) fn place_shelf(&mut self, shelf: Shelf, window: &mut Window) {
        let episodes = &mut self.episodes;
        let Some(loaded) = episodes.loaded.clone() else { return };
        let count = loaded.episodes.len();
        let season = loaded.season_id.clone().unwrap_or_default();
        if episodes.placed.as_ref() != Some(&season) {
            let rank = opening_rank(
                loaded.episodes.iter().map(|episode| episode.playing),
                loaded.episodes.iter().map(|episode| episode.watched),
            );
            episodes
                .list
                .set_offset(point(px(-shelf.centred(rank, count)), px(0.0)));
            episodes.placed = Some(season);
        }
        if let Some((mut glide, mut clock)) = episodes.glide.take() {
            glide.step(GLIDE, clock.tick(Instant::now()));
            if glide.rests(0.3) {
                glide.land();
            } else {
                episodes.glide = Some((glide, clock));
                window.request_animation_frame();
            }
            let at = glide.value.clamp(0.0, shelf.reach(count));
            episodes.list.set_offset(point(px(-at), px(0.0)));
        }
        // Une seule saison : son nom, sans bande où le ramener. L'attendre redessinait la scène sans fin.
        let banded = loaded.seasons.len() > 1;
        if banded && let Some(rank) = episodes.shown().and_then(|id| episodes.rank_of(id)) {
            let id = loaded.seasons[rank].id.clone();
            if episodes.revealed.as_ref() != Some(&id) {
                if reveal(&episodes.band, rank) {
                    episodes.revealed = Some(id);
                }
                window.request_animation_frame();
            }
        }
    }

    /// Les images sur lesquelles cette saison s'ouvrira, prêtes d'avance.
    pub(super) fn warm_season(&self, panel: &PlaybackEpisodesPanel, cx: &mut Context<Self>) {
        let shelf = Shelf::of(self.area());
        let episodes = &panel.episodes;
        let rank = opening_rank(
            episodes.iter().map(|episode| episode.playing),
            episodes.iter().map(|episode| episode.watched),
        );
        let shape = size(px(shelf.card), px(shelf.picture()));
        for episode in &episodes[shelf.seen(shelf.centred(rank, episodes.len()), episodes.len())] {
            if let Some(url) = self.episodes.pictures.get(&episode.item_id) {
                images::warm_at(url, shape, super::trickplay::window_scale(), cx);
            }
        }
    }

    /// Fait glisser le rayon de `by` points, depuis là où il va déjà.
    pub(super) fn glide_shelf(&mut self, by: f32, shelf: Shelf, cx: &mut Context<Self>) {
        let count = self.episodes.loaded.as_ref().map_or(0, |loaded| loaded.episodes.len());
        let here = -f32::from(self.episodes.list.offset().x);
        let (mut glide, clock) = (self.episodes.glide).unwrap_or((Sprung::at(here), Clock::new()));
        glide.target = (glide.target + by).clamp(0.0, shelf.reach(count));
        self.episodes.glide = Some((glide, clock));
        if device::reduced_motion() {
            let at = glide.target;
            self.episodes.glide = None;
            self.episodes.list.set_offset(point(px(-at), px(0.0)));
        }
        cx.notify();
    }

    /// La molette verticale fait aussi défiler le rayon : rien d'autre ne défile ici. Une piste prend déjà le geste de
    /// côté (`kit/wheel`).
    pub(super) fn wheel_shelf(&mut self, event: &ScrollEvent, shelf: Shelf, window: &Window, cx: &mut Context<Self>) {
        let delta = event.delta.pixel_delta(window.line_height());
        if delta.y.abs() <= delta.x.abs() {
            self.episodes.glide = None;
            return;
        }
        cx.stop_propagation();
        match event.delta {
            ScrollDelta::Lines(_) => {
                let step = shelf.left(1) - shelf.left(0);
                self.glide_shelf(-wheel::notches(event, window).y * step, shelf, cx);
            }
            ScrollDelta::Pixels(_) => {
                let count = self.episodes.loaded.as_ref().map_or(0, |loaded| loaded.episodes.len());
                let at = (-self.episodes.list.offset().x - delta.y).clamp(px(0.0), px(shelf.reach(count)));
                self.episodes.glide = None;
                self.episodes.list.set_offset(point(-at, px(0.0)));
                cx.notify();
            }
        }
    }
}
