//! Le rail d'une rangée (défilement, flèches, entrées) — session `accueil`.
//!
//! `MediaRow` du web : un titre (et « Tout voir »), puis une piste de cartes qui défile à
//! l'horizontale. La largeur des cartes est CALÉE : un nombre entier remplit la rangée. Les
//! flèches n'existent que du côté où la piste continue, et seulement pendant le survol. Une affiche survolée
//! S'OUVRE dans la rangée (`cards::open`) : ses voisines s'écartent, la piste glisse pour la montrer entière.
//!
//! ```ignore
//! let rail = cx.new(|cx| Rail::new("resume", t!("common:resumeWatching"), CardShape::Landscape, cx));
//! rail.update(cx, |rail, cx| rail.set_cards(models, cx));
//! div().child(rail.clone())
//! ```
pub mod arrows;
mod builders;
pub mod entrance;
pub mod follow;
mod held;
mod parts;
pub mod scroll;

use std::time::Instant;

use gpui::{
    Context, Entity, IntoElement, Pixels, Render, ScrollHandle, SharedString, Window, div, point, prelude::*, px,
};

use crate::cards::open::open_index;
use crate::cards::sizes::{self, CardSize, ROW_GAP};
use crate::cards::{CardShape, TitleCard, Tween, away};
use crate::theme;
use crate::wheel::HorizontalTrack;
use follow::Follower;
use scroll::{Glide, ScrollSide, resting_range, scroll_edges, scroll_step};

pub use parts::{ROW_FOOT, TRACK_FOOT, TRACK_TOP, row_header, row_header_animated, row_skeleton};

/// La largeur de la PAGE (`page::width` : la fenêtre moins la colonne et la barre de défilement).
pub fn page_width(window: &Window) -> Pixels {
    crate::page::width(window)
}

/// Les gouttières d'une page de la « Mue » : ses mots commencent à 34 de la colonne, finissent à 40 du bord.
pub const GUTTER_LEFT: Pixels = crate::page::PAD_LEFT;
pub const GUTTER_RIGHT: Pixels = crate::page::PAD_RIGHT;
/// Leur moyenne : la largeur des cartes se cale sur ce qui reste entre les deux.
const GUTTER: f32 = 37.0;

/// La largeur d'une carte de rangée dans cette page : un nombre entier la remplit.
pub fn card_width(shape: CardShape, size: CardSize, window: &Window) -> f32 {
    let (widths, vw) = match shape {
        CardShape::Poster => (sizes::poster_widths(size), sizes::POSTER_VW),
        CardShape::Landscape => (sizes::episode_widths(size), sizes::EPISODE_VW),
    };
    sizes::fitted_width(widths, vw, f32::from(page_width(window)), GUTTER)
}

pub struct Rail {
    id: SharedString,
    title: SharedString,
    see_all: Option<String>,
    /// La phrase qui suit le titre (`Rail::subtitle`).
    subtitle: Option<SharedString>,
    shape: CardShape,
    /// Les vignettes ouvrent la fiche (`TitleCard::detail_click`).
    detail_click: bool,
    size: CardSize,
    cards: Vec<Entity<TitleCard>>,
    scroll: ScrollHandle,
    hovered: bool,
    /// Le fondu des flèches (`.hover-reveal`, 200 ms).
    arrows: Tween,
    glide: Option<Glide>,
    /// La piste glisse pour montrer entière la carte qui s'ouvre.
    follow: Follower,
    /// L'entrée de la rangée (`rowEntrance`), et le cadre de sa piste à la dernière image.
    entrance: entrance::Entrance,
    track_bounds: entrance::TrackBounds,
    /// Survolée, la rangée ne bouge pas sous le curseur (`held.rs`).
    hold: held::Hold,
}

impl Rail {
    pub fn new(
        id: impl Into<SharedString>,
        title: impl Into<SharedString>,
        shape: CardShape,
        _: &mut Context<Self>,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            see_all: None,
            subtitle: None,
            shape,
            detail_click: false,
            size: CardSize::default(),
            cards: Vec::new(),
            scroll: ScrollHandle::new(),
            hovered: false,
            arrows: Tween::at(0.0),
            glide: None,
            follow: Follower::default(),
            entrance: entrance::Entrance::new(),
            track_bounds: Default::default(),
            hold: Default::default(),
        }
    }

    /// « Tout voir » : l'adresse de la page entière.
    pub fn set_title(&mut self, title: impl Into<SharedString>, cx: &mut Context<Self>) {
        let title = title.into();
        if self.title != title {
            self.title = title;
            cx.notify();
        }
    }

    pub fn is_empty(&self) -> bool {
        self.cards.is_empty()
    }

    fn set_hovered(&mut self, hovered: bool, cx: &mut Context<Self>) {
        if self.hovered != hovered {
            self.hovered = hovered;
            let target = if hovered { 1.0 } else { 0.0 };
            self.arrows
                .go(target, crate::cards::hover::REVEAL_IN, theme::ease_out());
            self.hold(hovered, cx);
            cx.notify();
        }
    }

    /// Les cartes de la piste. Une affiche ouverte prend sa place d'elle-même ; « Ouvrir la carte » coupé, elles
    /// s'écartent pour l'aperçu qui flotte sur l'une d'elles : celles d'avant reculent, celles d'après avancent.
    /// Hors champ, une carte laisse sa place (`cards::away`) ; `view` : la largeur de la page.
    fn spaced_cards(&self, view: f32, cx: &Context<Self>) -> Vec<gpui::AnyElement> {
        let rooms: Vec<(f32, f32)> = self.cards.iter().map(|card| card.read(cx).room(cx)).collect();
        let before: f32 = rooms.iter().map(|(left, _)| left).sum();
        let start = f32::from(GUTTER_LEFT + self.scroll.offset().x) - before;
        let widths = self.cards.iter().zip(&rooms).map(|(card, (left, right))| {
            let card = card.read(cx);
            (*left, f32::from(card.rest_width() + card.opened()), *right)
        });
        let places = away::along(start, ROW_GAP, widths);
        // L'entrée de la rangée se joue sur de vraies cartes.
        let settled = self.entrance.settled();
        self.cards
            .iter()
            .zip(rooms)
            .enumerate()
            .map(|(index, (card, (left, right)))| {
                // Tout recule de la place prise à gauche ; la carte la reprend à sa gauche.
                let lead = if index == 0 { -before } else { 0.0 };
                let spare = settled && away::out_of_sight(places[index], view);
                if let Some(place) = spare.then(|| card.read(cx).away(cx)).flatten() {
                    return place;
                }
                let element = if lead == 0.0 && left == 0.0 && right == 0.0 {
                    TitleCard::element(card, cx)
                } else {
                    div()
                        .flex()
                        .flex_none()
                        .ml(px(lead + left))
                        .mr(px(right))
                        .child(card.clone())
                        .into_any_element()
                };
                entrance::card(self.entrance, &self.id, index, element)
            })
            .collect()
    }

    /// Un pas de flèche, en douceur.
    fn step(&mut self, side: ScrollSide, stride: f32, cx: &mut Context<Self>) {
        let offset = -f32::from(self.scroll.offset().x);
        let range = f32::from(self.scroll.max_offset().x);
        let track = f32::from(self.scroll.bounds().size.width);
        let from = self.glide.map_or(offset, |glide| glide.to);
        let to = scroll_step(from, range, track, stride, side);
        self.follow.stop();
        self.glide = Some(Glide {
            from: offset,
            to,
            started: Instant::now(),
        });
        cx.notify();
    }
}

impl Render for Rail {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let viewport = page_width(window);
        let width = px(card_width(self.shape, self.size, window));
        for card in &self.cards {
            card.update(cx, |card, cx| card.set_width(width, cx));
        }
        // Le glissement d'un pas de flèche : la piste suit sa cible, image par image.
        if let Some(glide) = self.glide {
            let (position, done) = glide.at();
            self.scroll.set_offset(point(px(-position), px(0.0)));
            if done {
                self.glide = None;
            } else {
                window.request_animation_frame();
            }
        }
        let stride = f32::from(width) + ROW_GAP;
        let opened = open_index(&self.cards, cx);
        let opened = opened.map(|index| (index, f32::from(self.cards[index].read(cx).open_width())));
        if self.follow.step(&self.scroll, opened, stride, window) {
            self.glide = None;
        }
        let fade = self.arrows.value(theme::ease_out());
        if self.arrows.is_running() {
            window.request_animation_frame();
        }
        let offset = -f32::from(self.scroll.offset().x);
        let range = f32::from(self.scroll.max_offset().x);
        let grown = |card: &Entity<TitleCard>| {
            let card = card.read(cx);
            card.room(cx).1 + if card.is_open() { f32::from(card.opened()) } else { 0.0 }
        };
        let grown: f32 = self.cards.iter().map(grown).sum();
        let (more_left, more_right) = scroll_edges(offset, resting_range(range, grown));
        // L'entrée : retenue tant qu'on ne peut pas la voir, jouée une fois (`motion::entrance`).
        if !self.entrance.settled() {
            let reach = f32::from(viewport - GUTTER_LEFT);
            let visible = ((reach / stride).ceil().max(1.0) as usize).min(self.cards.len());
            let content = std::iter::once(self.id.to_string())
                .chain(
                    self.cards
                        .iter()
                        .take(visible)
                        .map(|card| card.read(cx).key().to_owned()),
                )
                .collect::<Vec<_>>()
                .join(",");
            let bounds = self.track_bounds.get();
            let has_cards = !self.cards.is_empty();
            self.entrance = entrance::advance(self.entrance, bounds, has_cards, visible, &content, window, cx);
        }
        let track_probe = entrance::track_probe(self.track_bounds.clone(), cx.entity_id(), !self.entrance.settled())
            .absolute()
            .inset_0();
        // Sous la mini-carte d'aperçu d'une de ses cartes, le pointeur est toujours dans la rangée.
        let over_mini = self.cards.iter().any(|card| card.read(cx).mini_hovered());
        if over_mini && !self.hovered {
            self.arrows.go(1.0, crate::cards::hover::REVEAL_IN, theme::ease_out());
        } else if !over_mini && !self.hovered {
            self.arrows.go(0.0, crate::cards::hover::REVEAL_IN, theme::ease_out());
        }
        let arrows_shown = self.hovered || over_mini || fade > 0.001;
        let id = self.id.clone();
        let arrow = |side: ScrollSide, shown: bool, window: &mut Window, cx: &mut Context<Self>| {
            let click = cx.listener(move |rail, _: &gpui::ClickEvent, _, cx| rail.step(side, stride, cx));
            let name = SharedString::from(format!("rail.{id}.{side:?}"));
            shown.then(|| parts::row_arrow(name, side, fade, click, window, cx))
        };
        let left = arrow(ScrollSide::Left, arrows_shown && more_left, window, cx);
        let right = arrow(ScrollSide::Right, arrows_shown && more_right, window, cx);

        let track = div()
            .id(SharedString::from(format!("rail-track-{}", self.id)))
            .flex()
            .gap(px(ROW_GAP))
            .pt(px(TRACK_TOP))
            .pb(px(TRACK_FOOT))
            .pl(GUTTER_LEFT)
            .pr(GUTTER_RIGHT)
            // Seul le geste HORIZONTAL fait défiler la piste : la molette verticale reste à la page.
            .horizontal_track()
            .track_scroll(&self.scroll)
            .children(self.spaced_cards(f32::from(viewport), cx));
        let header = entrance::header(
            self.entrance,
            &self.id,
            row_header_animated(
                &self.id,
                self.title.clone(),
                self.subtitle.clone(),
                self.see_all.clone(),
                window,
                cx,
            ),
        );
        div()
            .relative()
            .children(crate::bench::probe(format!("rail.{}", self.id)))
            .w_full()
            .mb(px(ROW_FOOT))
            .child(header)
            .child(
                div()
                    .id(SharedString::from(format!("rail-{}", self.id)))
                    .relative()
                    .child(track_probe)
                    .on_hover(cx.listener(|rail, hovered: &bool, _, cx| rail.set_hovered(*hovered, cx)))
                    .child(track)
                    .children(left)
                    .children(right),
            )
    }
}
