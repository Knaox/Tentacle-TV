//! Le rail d'une rangée (défilement, flèches, entrées) — session `accueil`.
//!
//! `MediaRow` du web : un titre (et « Tout voir »), puis une piste de cartes qui défile à
//! l'horizontale. La largeur des cartes est CALÉE : un nombre entier remplit la rangée. Les
//! flèches n'existent que du côté où la piste continue, et seulement pendant le survol.
//!
//! ```ignore
//! let rail = cx.new(|cx| Rail::new("resume", t!("common:resumeWatching"), CardShape::Landscape, cx));
//! rail.update(cx, |rail, cx| rail.set_cards(models, cx));
//! div().child(rail.clone())
//! ```
mod builders;
pub mod entrance;
mod parts;
pub mod scroll;

use std::time::Instant;

use gpui::{
    Context, Entity, IntoElement, Pixels, Render, ScrollHandle, SharedString, Window, div, point, prelude::*, px,
};
use tentacle_client::CardModel;

use crate::cards::sizes::{self, CardSize, ROW_GAP};
use crate::cards::{CardShape, TitleCard, Tween};
use crate::theme;
use crate::wheel::HorizontalTrack;
use scroll::{Glide, ScrollSide, resting_range, scroll_edges, scroll_step};

pub use parts::{row_header, row_header_animated, row_skeleton};

/// La barre de défilement de la page (`::-webkit-scrollbar { width: 8px }`) : la référence la
/// RÉSERVE à droite — sa page fait la fenêtre moins ces 8 points, et c'est sur cette largeur que
/// les cartes se calent (six affiches de 210 dans une fenêtre de 1440).
pub const PAGE_SCROLLBAR: Pixels = px(8.0);

/// La largeur de la PAGE dans cette fenêtre (la fenêtre moins sa barre de défilement).
pub fn page_width(window: &Window) -> Pixels {
    window.viewport_size().width - PAGE_SCROLLBAR
}

pub struct Rail {
    id: SharedString,
    title: SharedString,
    see_all: Option<String>,
    /// La phrase qui suit le titre (`Rail::subtitle`).
    subtitle: Option<SharedString>,
    shape: CardShape,
    size: CardSize,
    cards: Vec<Entity<TitleCard>>,
    scroll: ScrollHandle,
    hovered: bool,
    /// Le fondu des flèches (`.hover-reveal`, 200 ms).
    arrows: Tween,
    glide: Option<Glide>,
    /// L'entrée de la rangée (`rowEntrance`), et le cadre de sa piste à la dernière image.
    entrance: entrance::Entrance,
    track_bounds: entrance::TrackBounds,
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
            size: CardSize::default(),
            cards: Vec::new(),
            scroll: ScrollHandle::new(),
            hovered: false,
            arrows: Tween::at(0.0),
            glide: None,
            entrance: entrance::Entrance::new(),
            track_bounds: Default::default(),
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

    /// Les cartes de la rangée : une carte déjà là (même clé) garde son entité (et son survol),
    /// une nouvelle naît, une partie s'en va.
    pub fn set_cards(&mut self, models: Vec<CardModel>, cx: &mut Context<Self>) {
        // Les mêmes cartes, aux mêmes modèles : rien à faire (appelé à chaque rendu de la rangée).
        if models.len() == self.cards.len()
            && models
                .iter()
                .zip(&self.cards)
                .all(|(model, card)| card.read(cx).model() == model)
        {
            return;
        }
        let shape = self.shape;
        let mut kept: Vec<Entity<TitleCard>> = Vec::with_capacity(models.len());
        for model in models {
            let existing = self.cards.iter().find(|card| card.read(cx).key() == model.key).cloned();
            let card = match existing {
                Some(card) => {
                    card.update(cx, |card, cx| card.set_model(model, cx));
                    card
                }
                None => cx.new(|cx| TitleCard::new(model, shape, cx).in_rail()),
            };
            kept.push(card);
        }
        self.cards = kept;
        cx.notify();
    }

    /// La largeur d'une carte dans une fenêtre de cette largeur.
    fn card_width(&self, viewport: Pixels) -> Pixels {
        let (widths, vw) = match self.shape {
            CardShape::Poster => (sizes::poster_widths(self.size), sizes::POSTER_VW),
            CardShape::Landscape => (sizes::episode_widths(self.size), sizes::EPISODE_VW),
        };
        px(sizes::fitted_width(
            widths,
            vw,
            f32::from(viewport),
            f32::from(theme::ROW_GUTTER_DESKTOP),
        ))
    }

    fn set_hovered(&mut self, hovered: bool, cx: &mut Context<Self>) {
        if self.hovered != hovered {
            self.hovered = hovered;
            let target = if hovered { 1.0 } else { 0.0 };
            self.arrows
                .go(target, crate::cards::hover::REVEAL_IN, theme::ease_out());
            cx.notify();
        }
    }

    /// Les cartes de la piste, écartées pour la mini-carte d'aperçu de l'une d'elles
    /// (`previewRoom` du web) : celles d'avant reculent, celles d'après avancent, la carte ne
    /// bouge pas.
    fn spaced_cards(&self, cx: &Context<Self>) -> Vec<gpui::AnyElement> {
        let rooms: Vec<(f32, f32)> = self.cards.iter().map(|card| card.read(cx).room()).collect();
        let before: f32 = rooms.iter().map(|(left, _)| left).sum();
        self.cards
            .iter()
            .zip(rooms)
            .enumerate()
            .map(|(index, (card, (left, right)))| {
                // Tout recule de la place prise à gauche ; la carte la reprend à sa gauche.
                let lead = if index == 0 { -before } else { 0.0 };
                let element = if lead == 0.0 && left == 0.0 && right == 0.0 {
                    card.clone().into_any_element()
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
        let width = self.card_width(viewport);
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
        let fade = self.arrows.value(theme::ease_out());
        if self.arrows.is_running() {
            window.request_animation_frame();
        }
        let offset = -f32::from(self.scroll.offset().x);
        let range = f32::from(self.scroll.max_offset().x);
        let grown: f32 = self.cards.iter().map(|card| card.read(cx).room().1).sum();
        let (more_left, more_right) = scroll_edges(offset, resting_range(range, grown));
        let stride = f32::from(width) + ROW_GAP;
        // L'entrée : retenue tant qu'on ne peut pas la voir, jouée une fois (`motion::entrance`).
        if !self.entrance.settled() {
            let reach = f32::from(viewport) - f32::from(theme::ROW_GUTTER_DESKTOP);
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
            .pt(px(32.0))
            .pb(px(24.0))
            .px(theme::ROW_GUTTER_DESKTOP)
            // Seul le geste HORIZONTAL fait défiler la piste : la molette verticale reste à la page.
            .horizontal_track()
            .track_scroll(&self.scroll)
            .children(self.spaced_cards(cx));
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
            .mb(px(40.0))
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
