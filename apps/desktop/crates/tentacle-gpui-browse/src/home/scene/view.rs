//! LE DESSIN de la scène : le décor d'un bord à l'autre, et, calés au pied, les mots, les boutons, la bande.
use std::time::Duration;

use gpui::{
    Bounds, Context, IntoElement, MouseMoveEvent, Pixels, Render, Size, Window, canvas, div, prelude::*, px, size,
};
use tentacle_gpui_kit::cards::Tween;
use tentacle_gpui_kit::motion::aside;
use tentacle_gpui_kit::motion::billboard::timing::fade;
use tentacle_gpui_kit::theme::{self, Scope, TitleSize, film, scoped};
use tentacle_gpui_kit::{bench, carry, device, page, rail};

use super::glow::{Inks, needed};
use super::layout::layout;
use super::veils::edge;
use super::{Scene, words};

/// L'entrée des mots d'un titre : un fondu, à leur place.
const ENTRY: Duration = Duration::from_millis(240);
/// La largeur des mots (`.scene > .in`).
const WORDS: f32 = 900.0;

impl Scene {
    /// L'opacité de la lueur derrière chaque ligne ; rien sur presque toutes les images.
    fn glows(
        &mut self,
        lines: &[Bounds<Pixels>],
        scene: Size<Pixels>,
        window: &mut Window,
        cx: &Context<Self>,
    ) -> [f32; words::LINES] {
        let p = theme::palette();
        if let Some(lights) = self.decor.read(cx).lights() {
            let inks = Inks {
                page: p.surface_0,
                edge: edge(p.surface_0),
                text: super::shade::ink(),
            };
            for (glow, line) in self.glows.iter_mut().zip(lines) {
                glow.go(needed(lights, scene, *line, inks), ENTRY, theme::ease_out());
            }
        }
        if self.glows.iter().any(Tween::is_running) {
            window.request_animation_frame();
        }
        std::array::from_fn(|index| self.glows[index].value(theme::ease_out()))
    }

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
        let art = title.backdrop.clone().or_else(|| title.card.poster_url.clone());
        match &art {
            // Un décor presque sans couleur prend celle de son affiche.
            Some(url) => film::show_any(&[Some(url), title.card.poster_url.as_deref()], cx),
            // Ni décor ni affiche : ni l'image ni les couleurs du titre d'avant.
            None if page::speaks() => film::clear(cx),
            None => {}
        }
        let (left, right) = (
            page::bleed() + rail::GUTTER_LEFT,
            page::bleed_right() + rail::GUTTER_RIGHT,
        );
        let content = f32::from(page::width(window) - rail::GUTTER_LEFT - rail::GUTTER_RIGHT);
        let line = f32::from(theme::title(TitleSize::D0, window).line_height);
        let (height, thumbs) = (f32::from(page::height(window)), self.titles.strip.len());
        let mut at = layout(content, height, line, thumbs);
        if self.fold() {
            at = self.folded(layout(content, height, line, thumbs + self.folding.len()), at);
            window.request_animation_frame();
        }
        self.height = px(at.height);
        let full = size(page::bleed() + page::width(window) + page::bleed_right(), px(at.height));
        let chosen = self.chosen;
        self.decor.update(cx, |decor, cx| {
            decor.place(full, left, cx);
            let aspect = if title.backdrop.is_some() {
                16.0 / 9.0
            } else {
                2.0 / 3.0
            };
            match &art {
                Some(url) => decor.show(url, aspect, chosen, cx),
                None => decor.show_nothing(cx),
            }
        });
        // Loin au-dessus de l'écran : sa place seule, ses couleurs restent.
        let away = page::scroll_top(cx) > self.height + px(200.0);
        self.decor.update(cx, |decor, _| decor.set_away(away));
        if away {
            let place = div().relative().w(full.width).h(full.height).flex_none();
            return place.child(carry::watch(200.0)).into_any_element();
        }
        self.arm(cx);
        let entry = self.entry(window);
        let hands = self.hands.clone();
        let scene = cx.entity();
        // Tout geste dans la fenêtre compte pour la rotation (« quelqu'un est devant »).
        let watcher = canvas(
            |_, _, _| {},
            move |_, _, window, _| {
                let scene = scene.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, _, _, cx| {
                    scene.update(cx, |scene, cx| scene.follow_hand(event, cx));
                });
            },
        );
        // Sombre dans les deux schémas : en clair, l'image garde sa vivacité, et la scène s'arrête net sur la page.
        let picture = scoped(Scope::Dark, || {
            for near in self.titles.beside(&title.id) {
                words::warm(near, &at, px(content.min(WORDS)), window, cx);
            }
            let lines = words::lines(&title, &at, left, window);
            let glows = self.glows(&lines, full, window, cx);
            let words = div()
                .opacity(entry)
                .max_w(px(WORDS))
                .child(words::words(&title, &at, px(content.min(WORDS)), &lines, &glows))
                .child(self.buttons(&title, window, cx));
            let column = div()
                .absolute()
                .left(left)
                .right(right)
                .bottom(px(at.foot))
                .flex()
                .flex_col()
                .child(
                    canvas(move |bounds, _, _| hands.set(Some(bounds)), |_, _, _, _| {})
                        .absolute()
                        .size_full(),
                )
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
                .absolute()
                .inset_0()
                // Sous une image absente. En sombre, c'est déjà la couleur de la page.
                .bg(theme::palette().surface_0)
                .child(aside::behind(div().absolute().inset_0().child(self.decor.clone()), cx))
                .child(column)
        });
        div()
            .relative()
            .children(bench::probe("scene"))
            .w(full.width)
            .h(full.height)
            .flex_none()
            .overflow_hidden()
            .child(picture)
            .child(watcher.absolute().size_0())
            // La page défile sans la refaire : elle le fera quand la scène sera loin (`scroll_top`, plus haut).
            .child(carry::watch(200.0))
            // Hors de la portée sombre : un menu se dessine après l'arbre, aux couleurs de la page.
            .children(self.menu_layer(cx))
            .into_any_element()
    }
}
