//! Le CONTENU du cadre de la bannière de l'accueil : son texte et ses actions (qui fondent
//! ensemble à chaque diapositive, `slideText` + `fadeIn` : 220 ms), ses flèches et ses tirets.
//! Le décor (fond, halo, voiles, filet) est au `stage`.
use gpui::{AnyElement, ClickEvent, Context, Window, div, prelude::*, px};
use tentacle_gpui_kit::theme;

use super::actions::{Click, HeroAction};
use super::{HeroBanner, actions, content, controls, motion};

impl HeroBanner {
    /// Ce que le cadre porte par-dessus son décor.
    pub(super) fn content(&self, viewport: f32, window: &mut gpui::Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let slide = &self.slides[self.index];
        let (travel, since) = {
            let stage = self.stage.read(cx);
            (stage.travel(), stage.since())
        };
        let text_in = motion::fade(since, theme::DURATION_BASE);
        let entity = cx.entity();
        let on = |action: HeroAction| Self::click(&entity, action);
        let mut layers = vec![
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom(px(40.0))
                .pl(px(80.0))
                .pr(px(48.0))
                .child(
                    div()
                        .max_w(px(576.0))
                        .opacity(text_in)
                        .child(content::text_block(slide, viewport))
                        .child(actions::actions(slide, self.states[self.index], on, window, cx)),
                )
                .into_any_element(),
        ];
        if self.slides.len() > 1 {
            let select = |index: usize| -> Click {
                let entity = entity.clone();
                Box::new(move |_: &ClickEvent, _: &mut Window, cx: &mut gpui::App| {
                    entity.update(cx, |banner, cx| banner.go_to(index, cx));
                })
            };
            let step = |delta: isize| -> Click {
                let entity = entity.clone();
                Box::new(move |_: &ClickEvent, _: &mut Window, cx: &mut gpui::App| {
                    entity.update(cx, |banner, cx| banner.step(delta, cx));
                })
            };
            layers.push(controls::arrow(false, step(-1), window, cx).into_any_element());
            layers.push(controls::arrow(true, step(1), window, cx).into_any_element());
            layers.push(controls::indicators(self.slides.len(), self.index, travel, select).into_any_element());
        }
        layers
    }
}
