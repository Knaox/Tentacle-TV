//! LA FEUILLE AVANT SA VUE. Dans l'image du clic : l'en-tête, à sa taille, avec ce que la carte savait ; dessous, la
//! place de ce qui vient. La vue arrive : les mêmes blocs aux mêmes places, le reste paraît en fondu, et la grande image
//! prend la suite de la petite sans que le fond s'éteigne entre les deux.
use std::time::{Duration, Instant};

use gpui::{AnyElement, App, Context, Corners, Pixels, Size, Window, div, prelude::*, px, size};
use tentacle_client::{ViewDocument, ViewImage, ViewWidth};
use tentacle_gpui_kit::images::{self, ImageBox, Placeholder};
use tentacle_gpui_kit::theme::{self, Skin};

use super::Pane;
use super::render::{SHEET_PAD, opening};
use crate::ask::ViewAddress;
use crate::cache::{self, Shape};
use crate::seed::{self, Seed};
use crate::{look, media, summaries, waiting};

/// Ce qu'une feuille laisse de chaque côté d'elle dans une fenêtre étroite (`modal`).
const ASIDE: f32 = 16.0;
/// La scène d'une fiche, dans sa feuille.
const HERO: f32 = 560.0;
/// Une affiche tient lieu de fond : floutée, décodée au quart (elle n'a plus de détail).
const SOFT: f32 = 4.0;
const SOFT_BLUR: Pixels = px(7.0);
/// Sous le titre d'une fiche : ses faits (38), une ligne de logos ou une phrase (38), ses gestes (60) ; une ligne de plus
/// pour un élément qui dit où il en est.
const BELOW: f32 = 136.0;
const ONE_MORE: f32 = 36.0;
/// Le résumé connu ne remplace l'attente qu'après ce temps : la vue, d'ordinaire, est là avant lui.
const TELL_AFTER: Duration = Duration::from_millis(350);
/// Le fondu de ce qui prend la place d'une attente.
pub(crate) const ARRIVAL: Duration = Duration::from_millis(180);
/// La petite image reste dessous le temps du fondu de la grande.
const UNDER: Duration = Duration::from_millis(320);

/// La taille de la scène d'une fiche dans cette fenêtre : une feuille d'un écran bas garde ses boutons visibles, et un
/// peu de sa suite.
pub(crate) fn hero_size(window: &Window, cx: &App) -> Size<Pixels> {
    let room = f32::from(crate::sheet::sheet_room(window, cx) - px(44.0));
    let width = f32::from(window.viewport_size().width) - ASIDE * 2.0;
    size(px(crate::sheet::sheet_width(None).min(width)), px(room.min(HERO)))
}

/// Une vue peut-elle être semée ? Sa route s'ouvre d'habitude sur un en-tête à fond d'image ; on n'en sait rien : seulement
/// si le geste principal de l'élément y mène (sa fiche, pas un choix ni un réglage) et qu'il a un fond. PUR, testé.
fn seedable(shape: Option<Shape>, leads: bool, soft: bool) -> bool {
    shape.map_or(leads && !soft, |shape| shape.hero)
}

impl Pane {
    /// Ce que ce volet sait déjà de la vue qu'il ouvre.
    pub(crate) fn seed_for(&self, address: &ViewAddress, cx: &App) -> Option<Seed> {
        let shape = cache::shape(cx, address);
        let more = self.ui.more.values();
        let nodes = self.doc.as_ref().map_or(&[][..], |doc| &doc.body);
        seed::find(nodes, more, &address.path, &address.state).filter(|seed| seedable(shape, seed.leads, seed.soft))
    }

    /// La largeur que la feuille prend : celle que sa vue demande, sinon celle de la dernière vue de sa route.
    pub(crate) fn sheet_width(&self, cx: &App) -> Option<Option<ViewWidth>> {
        match &self.doc {
            Some(doc) => Some(doc.width),
            None => cache::shape(cx, &self.address).map(|shape| shape.width),
        }
    }

    /// La feuille attend-elle encore sa vue, avec de quoi montrer ?
    pub(crate) fn is_seeded(&self) -> bool {
        self.doc.is_none() && self.seed.is_some()
    }

    /// À la naissance d'un volet semé : la place que son en-tête garde, et l'heure où son résumé paraîtra.
    pub(super) fn sow(&mut self, cx: &mut Context<Self>) {
        let Some(seed) = &self.seed else { return };
        self.ui.sown = true;
        self.ui.under_title = px(BELOW + if seed.told { ONE_MORE } else { 0.0 });
        summaries::want(seed.subject.as_deref(), cx);
        cx.spawn(async move |pane, cx| {
            cx.background_executor().timer(TELL_AFTER).await;
            let _ = pane.update(cx, |_, cx| cx.notify());
        })
        .detach();
    }

    /// Ce que l'écran montre de ce volet : sa vue, sinon sa graine.
    pub(crate) fn shown_doc(&self) -> Option<std::rc::Rc<ViewDocument>> {
        let seeded = || self.seed.as_ref().map(|seed| seed.doc.clone());
        self.doc.clone().or_else(seeded)
    }

    /// Les couleurs de la fiche : celles de son image ; celles d'avant tant que les siennes ne sont pas sues.
    pub(crate) fn hero_skin(&mut self, image: &ViewImage, cx: &mut Context<Self>) -> Option<Skin> {
        let skin = self.skin_of(image, cx).or(self.ui.hero_skin);
        self.ui.hero_skin = skin;
        skin
    }

    /// Le dessous de la scène d'une fiche semée : l'image de la carte, tant que la grande n'est pas pleine.
    pub(crate) fn under(
        &mut self,
        key: &str,
        main: &ViewImage,
        corners: Corners<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let seed = self.seed.as_ref()?;
        let (soft, ground) = (seed.soft, opening(&seed.doc)?.clone());
        let hero = hero_size(window, cx);
        if self.doc.is_some() && self.covered(main, &ground, soft, hero, window, cx) {
            self.seed = None;
            return None;
        }
        let shown = if soft {
            size(hero.width / SOFT, hero.height / SOFT)
        } else {
            hero
        };
        let picture = ImageBox::new(look::id(key, "under"), media::shown_url(&ground, cx))
            .display_size(shown)
            .placeholder(Placeholder::None)
            .eager()
            .corners(corners);
        let picture = if soft { picture.blur(SOFT_BLUR) } else { picture };
        Some(div().absolute().inset_0().child(picture).into_any_element())
    }

    /// La grande image cache-t-elle celle de la carte ? (La même adresse : elle l'est déjà.)
    fn covered(
        &mut self,
        main: &ViewImage,
        ground: &ViewImage,
        soft: bool,
        hero: Size<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if !soft && main.url == ground.url {
            return true;
        }
        let Some(url) = media::shown_url(main, cx) else {
            return false;
        };
        match images::decoded(&url, hero, false, window, cx) {
            // Elle ne viendra pas : celle de la carte reste.
            Some(false) | None => false,
            Some(true) => {
                let since = *self.ui.covered.get_or_insert_with(Instant::now);
                if since.elapsed() < UNDER {
                    window.request_animation_frame();
                    return false;
                }
                true
            }
        }
    }

    /// Le corps d'une feuille semée : la place de ce qui vient, ou le refus.
    pub(super) fn seeded_body(&mut self, cx: &mut Context<Self>) -> gpui::Div {
        if let Some(code) = self.failed.clone() {
            return self.failed_view(&code, cx);
        }
        let subject = self.seed.as_ref().and_then(|seed| seed.subject.clone());
        let late = self.born.elapsed() >= TELL_AFTER;
        let overview = summaries::of(subject.as_deref(), cx).filter(|_| late);
        self.sheet_wait(overview.as_deref(), cx)
    }

    /// Une feuille dont on ne sait rien : à la forme de la dernière de sa route.
    pub(super) fn sheet_skeleton(&mut self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let shape = cache::shape(cx, &self.address).unwrap_or_default();
        let hero = shape.hero.then(|| {
            div()
                .w_full()
                .h(hero_size(window, cx).height)
                .rounded_t(crate::nodes::SHEET_RADIUS)
                .bg(theme::palette().fill_faint)
                .flex()
                .items_end()
                .p(px(36.0))
                .child(waiting::gestures())
        });
        let body = self.sheet_wait(None, cx);
        div()
            .w_full()
            .children(hero)
            .child(div().w_full().p(px(SHEET_PAD)).child(body))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_title_sheet_is_seeded() {
        let of = |hero| {
            Some(Shape {
                hero,
                ..Shape::default()
            })
        };
        assert!(
            seedable(None, true, false),
            "jamais vue : le geste principal d'un élément qui a son fond"
        );
        assert!(!seedable(None, true, true), "sans fond, ce peut être un album");
        assert!(!seedable(None, false, false), "un autre geste : peut-être un choix");
        assert!(seedable(of(true), false, true), "sa route s'ouvre sur une scène");
        assert!(!seedable(of(false), true, false), "sa route n'a pas cette forme");
    }
}
