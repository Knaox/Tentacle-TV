//! LA SCÈNE de « Pour vous » : le titre à la une, d'un bord à l'autre et sous la colonne, comme à l'accueil —
//! le même décor (`home::scene::decor` : fondu enchaîné, voiles, lent mouvement). En haut, « Pour vous ·
//! Affiner » et les filtres ; au pied, les mots et les gestes à gauche, « Ou bien » à droite : en choisir un
//! change le décor, le titre et les couleurs de toute la page.
//!
//! Calme par construction : rien ne tourne ; le titre ne change qu'au clic. Sombre dans les deux schémas :
//! en clair l'image garde ses couleurs, et la scène s'arrête net sur la page.
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

use gpui::{AnyElement, Bounds, Context, Pixels, Size, Window, div, point, prelude::*, px, size};
use tentacle_client::{RecoPageView, RecoSpotlightItem};
use tentacle_gpui_kit::cards::Tween;
use tentacle_gpui_kit::motion::aside;
use tentacle_gpui_kit::motion::mover::{self, Go, Pose, mover};
use tentacle_gpui_kit::motion::spring::SLIDE;
use tentacle_gpui_kit::paint::shore;
use tentacle_gpui_kit::theme::{self, Scope, TitleSize, film, scoped};
use tentacle_gpui_kit::{bench, comeback, page};

use super::switch::{RecoSection, section_switch};
use super::{RecoPage, choices, maquette, words};
use crate::home::scene::glow::{Inks, needed};
use crate::home::scene::veils::edge;

/// `max(84vh, 620px)`, sans jamais dépasser une petite fenêtre.
const SHARE: f32 = 0.84;
const LOWEST: f32 = 500.0;
/// Où commence le haut (le sélecteur), et le pied des mots.
const TOP: f32 = 62.0;
const FOOT: f32 = 30.0;
/// La largeur des mots.
const WORDS: f32 = 900.0;
/// L'entrée des mots d'un titre choisi : ils montent d'autant en paraissant.
const RISE: f32 = 18.0;
/// Le temps d'une lueur.
const ENTRY: Duration = Duration::from_millis(460);
/// Ce que « Pour vous » garde pour quand on y revient : le titre choisi.
pub(super) const KEPT: &str = "reco.picked";

/// Les mesures d'une scène.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Layout {
    pub height: f32,
    pub title_lines: usize,
    pub overview_lines: usize,
}

/// Les boutons d'abord, puis la raison et les faits ; c'est le résumé qui cède dans une petite fenêtre, puis
/// une ligne du titre. `line` : la hauteur d'une ligne du titre. PUR.
pub(super) fn layout(window: f32, line: f32) -> Layout {
    let height = (window * SHARE).max(LOWEST.min(window)).round();
    let fixed = TOP + 34.0 + 12.0 + words::KICKER + words::FACTS + words::BUTTONS + FOOT;
    let room = height - fixed;
    let title_lines = if room - 2.0 * line >= 12.0 + words::LINE { 2 } else { 1 };
    let left = room - title_lines as f32 * line - 12.0;
    Layout {
        height,
        title_lines,
        overview_lines: ((left / words::LINE).floor().max(0.0) as usize).min(3),
    }
}

/// Les lueurs derrière la raison, les faits et le résumé, et l'entrée des mots.
pub(super) struct Dressing {
    /// Un titre vient d'être choisi : ses mots montent, son image sort de sa vignette.
    turned: bool,
    /// La place de chaque vignette « Ou bien », par titre.
    pub thumbs: Rc<RefCell<HashMap<String, Bounds<Pixels>>>>,
    glows: [Tween; words::GLOWS],
}

impl Default for Dressing {
    fn default() -> Self {
        Self {
            turned: false,
            thumbs: Rc::default(),
            glows: [Tween::at(0.0); words::GLOWS],
        }
    }
}

/// Un sélecteur posé sur l'image : une encre dessous, il se lit sur la plus claire.
fn held(control: impl IntoElement) -> gpui::Div {
    let ink = gpui::Rgba {
        a: 0.62,
        ..theme::palette().surface_0
    };
    div().flex_none().rounded(theme::RADIUS_PILL).bg(ink).child(control)
}

impl RecoPage {
    /// Les titres que la une propose, dans l'ordre du moteur, moins ceux écartés ici.
    fn choices(&self, view: &RecoPageView) -> Vec<RecoSpotlightItem> {
        let served = view.spotlight.clone().or_else(|| maquette::spotlight(view));
        served
            .into_iter()
            .flat_map(|spotlight| spotlight.choices)
            .filter(|choice| !self.dismissed.contains(&choice.key))
            .collect()
    }

    /// L'image de la scène, et sa forme : le décor ; son affiche, quand la bibliothèque n'a pas de décor de lui.
    fn art(&self, item: &RecoSpotlightItem) -> Option<(String, f32)> {
        let card = self.card.as_ref().and_then(|(_, card)| card.as_ref());
        let card = card.filter(|card| item.jellyfin_item_id.as_ref() == Some(&card.item.id));
        let bare = card.is_some_and(|card| card.item.backdrop_image_tags.as_ref().is_none_or(Vec::is_empty));
        let decor = item.backdrop_url.clone();
        match decor.filter(|url| !(bare && url.contains("/Images/Backdrop"))) {
            Some(url) => Some((url, 16.0 / 9.0)),
            None => card
                .and_then(|card| card.poster_url.clone())
                .map(|url| (url, 2.0 / 3.0)),
        }
    }

    /// Met ce titre à la une.
    pub(super) fn pick(&mut self, key: String, cx: &mut Context<Self>) {
        if self.staged.as_ref() == Some(&key) {
            return;
        }
        comeback::keep(KEPT, key.clone(), cx);
        self.picked = Some(key);
        self.dressing.turned = true;
        cx.notify();
    }

    fn glows(
        &mut self,
        lines: &[Bounds<Pixels>],
        scene: Size<Pixels>,
        window: &mut Window,
        cx: &Context<Self>,
    ) -> [f32; words::GLOWS] {
        let p = theme::palette();
        let glows = &mut self.dressing.glows;
        if let Some(lights) = self.decor.read(cx).lights() {
            let inks = Inks {
                page: p.surface_0,
                edge: edge(p.surface_0),
                text: p.text_secondary,
            };
            for (glow, line) in glows.iter_mut().zip(lines) {
                glow.go(needed(lights, scene, *line, inks), ENTRY, theme::ease_out());
            }
        }
        if glows.iter().any(Tween::is_running) {
            window.request_animation_frame();
        }
        std::array::from_fn(|index| glows[index].value(theme::ease_out()))
    }

    /// La scène ; `None` : le moteur n'a rien de personnel à mettre en avant.
    pub(super) fn scene(
        &mut self,
        view: &RecoPageView,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let choices = self.choices(view);
        let item = self
            .picked
            .as_ref()
            .and_then(|key| choices.iter().find(|choice| &choice.key == key))
            .or_else(|| choices.first())?
            .clone();
        self.stage_item(&item, cx);
        let art = self.art(&item);
        match &art {
            Some((url, _)) => film::show(Some(url), cx),
            // Ni décor ni affiche : ni l'image ni les couleurs du titre d'avant.
            None if page::speaks() => film::clear(cx),
            None => {}
        }
        let (left, right) = (page::bleed() + page::PAD_LEFT, page::bleed_right() + page::PAD_RIGHT);
        let content = f32::from(page::width(window) - page::PAD_LEFT - page::PAD_RIGHT);
        let line = f32::from(theme::title(TitleSize::D0, window).line_height);
        let at = layout(f32::from(page::height(window)), line);
        let full = size(page::bleed() + page::width(window) + page::bleed_right(), px(at.height));
        page::scene_height(full.height, cx);
        let words_key = mover::key(("reco.words", cx.entity_id()));
        let turned = std::mem::take(&mut self.dressing.turned);
        if turned {
            let from = Pose {
                y: RISE,
                ..Pose::born(1.0)
            };
            mover::leave_from(words_key, from, Go::with(SLIDE), window, cx);
        }
        let thumb = self.dressing.thumbs.borrow().get(&item.key).copied().filter(|_| turned);
        self.decor.update(cx, |decor, cx| {
            decor.place(full, left, cx);
            match &art {
                Some((url, aspect)) => decor.show_from(url, *aspect, thumb, cx),
                None => decor.show_nothing(cx),
            }
        });
        // Les faits du titre pas encore là : les mots l'attendent, son logo ne remplace pas un titre déjà lu.
        let known = item.jellyfin_item_id.is_none()
            || self
                .card
                .as_ref()
                .is_some_and(|(id, _)| item.jellyfin_item_id.as_ref() == Some(id));
        let card = self.card.as_ref().filter(|_| known).and_then(|(_, card)| card.clone());
        let card = card.filter(|_| item.jellyfin_item_id.is_some());
        let decor = aside::behind(div().absolute().inset_0().child(self.decor.clone()), cx);
        let scene = scoped(Scope::Dark, || {
            let text = words::Words::new(&item, card.as_ref(), at, px(content.min(WORDS)));
            let lines = text.lines(point(left, px(at.height - FOOT)), window);
            let glows = self.glows(&lines, full, window, cx);
            let gestures = self.gestures(&item, card.as_ref(), cx);
            let more = choices::strip(&choices, &item.key, content, &self.dressing.thumbs, cx);
            div()
                .absolute()
                .inset_0()
                // Sous une image absente. En sombre, c'est déjà la couleur de la page.
                .bg(theme::palette().surface_0)
                .child(decor)
                .child(
                    div()
                        .absolute()
                        .left(left)
                        .right(right)
                        .top(px(TOP))
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(held(section_switch(RecoSection::ForYou)))
                        .child(held(self.filters.clone())),
                )
                .child(
                    div()
                        .absolute()
                        .left(left)
                        .right(right)
                        .bottom(px(FOOT))
                        .when(!known, |foot| foot.opacity(0.0))
                        .child(mover(
                            words_key,
                            div().max_w(px(WORDS)).child(text.draw(&lines, &glows)),
                        ))
                        .child(
                            div()
                                .mt(px(22.0))
                                .flex()
                                .items_end()
                                .justify_between()
                                .gap(px(32.0))
                                .child(gestures)
                                .children(more),
                        ),
                )
        });
        let scene = div()
            .relative()
            .children(bench::probe("reco.scene"))
            .w(full.width)
            .h(full.height)
            .flex_none()
            .overflow_hidden()
            .child(scene);
        let shore = shore::below(window).map(|shore| aside::behind(shore, cx));
        Some(div().child(scene).children(shore).into_any_element())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scene_leaves_the_next_section_in_sight_and_keeps_its_buttons_in_a_small_window() {
        let wide = layout(900.0, 135.0);
        assert_eq!((wide.height, wide.title_lines, wide.overview_lines), (756.0, 2, 3));
        let small = layout(600.0, 62.0);
        assert!(small.height < 600.0 && small.title_lines >= 1, "{small:?}");
        let used = TOP + 34.0 + 12.0 + words::KICKER + words::FACTS + words::BUTTONS + FOOT;
        let text = small.title_lines as f32 * 62.0 + small.overview_lines as f32 * words::LINE;
        assert!(used + text <= small.height, "{small:?}");
    }
}
