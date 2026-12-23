//! LE DESSIN de la scène : le décor d'un bord à l'autre, et, calés au pied, les mots, les boutons, la bande.
use std::time::Duration;

use gpui::{Context, IntoElement, MouseMoveEvent, Render, Window, canvas, div, prelude::*, px, size};
use tentacle_gpui_kit::motion::billboard::timing::fade;
use tentacle_gpui_kit::theme::{self, TitleSize, film};
use tentacle_gpui_kit::{bench, device, page, rail};

use super::layout::layout;
use super::{Scene, words};

/// L'entrée des mots d'un titre : ils montent de 14 points en paraissant.
const ENTRY: Duration = Duration::from_millis(460);
const RISE: f32 = 14.0;
/// La largeur des mots (`.scene > .in`).
const WORDS: f32 = 900.0;

impl Scene {
    /// L'avancée de l'entrée des mots ; posés d'emblée à la première ouverture.
    fn entry(&self, window: &mut Window) -> f32 {
        let Some(since) = self.since.filter(|_| !device::reduced_motion()) else {
            return 1.0;
        };
        let elapsed = since.elapsed();
        if elapsed < ENTRY {
            window.request_animation_frame();
        }
        fade(elapsed, ENTRY)
    }
}

impl Render for Scene {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(title) = self.title().cloned() else {
            return div().into_any_element();
        };
        let picture = title.backdrop.clone().or_else(|| title.card.poster_url.clone());
        film::show(picture.as_deref(), cx);
        let (left, right) = (
            page::bleed() + rail::GUTTER_LEFT,
            page::bleed_right() + rail::GUTTER_RIGHT,
        );
        let content = f32::from(page::width(window) - rail::GUTTER_LEFT - rail::GUTTER_RIGHT);
        let line = f32::from(theme::title(TitleSize::D0, window).line_height);
        let at = layout(content, f32::from(page::height(window)), line, self.titles.strip.len());
        self.height = px(at.height);
        let full = size(page::bleed() + page::width(window) + page::bleed_right(), px(at.height));
        self.decor.update(cx, |decor, cx| {
            decor.place(full, left, cx);
            if let Some(url) = &picture {
                decor.show(url, cx);
            }
        });
        // Loin au-dessus de l'écran : sa place seule, ses couleurs restent.
        if page::scroll_top(cx) > self.height + px(200.0) {
            return div().w(full.width).h(full.height).flex_none().into_any_element();
        }
        self.arm(cx);
        let entry = self.entry(window);
        let scene = cx.entity();
        // Tout geste dans la fenêtre compte pour la rotation (« quelqu'un est devant »).
        let watcher = canvas(
            |_, _, _| {},
            move |_, _, window, _| {
                let scene = scene.clone();
                window.on_mouse_event(move |_: &MouseMoveEvent, _, _, cx| {
                    scene.update(cx, |scene, cx| scene.wake(cx));
                });
            },
        );
        let words = div()
            .relative()
            .top(px(RISE * (1.0 - entry)))
            .opacity(entry)
            .max_w(px(WORDS))
            .child(words::words(&title, &at, px(content.min(WORDS))))
            .child(self.buttons(&title, window, cx));
        let column = div()
            .absolute()
            .left(left)
            .right(right)
            .bottom(px(at.foot))
            .flex()
            .flex_col()
            .child(
                div()
                    .id("scene-words")
                    .on_hover(cx.listener(|scene, hovered: &bool, _, cx| {
                        scene.pointed = *hovered;
                        scene.arm(cx);
                    }))
                    .child(words),
            )
            .children(self.strip(&at, window, cx));
        div()
            .relative()
            .children(bench::probe("scene"))
            .w(full.width)
            .h(full.height)
            .flex_none()
            .overflow_hidden()
            .child(div().absolute().inset_0().child(self.decor.clone()))
            .child(watcher.absolute().size_0())
            .child(column)
            .children(self.menu_layer(cx))
            .into_any_element()
    }
}
