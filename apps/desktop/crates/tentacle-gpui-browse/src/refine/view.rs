//! CE QUE MONTRE « Affiner » : l'en-tête (« Pour vous · Affiner », les compteurs), puis la pile entre ses mots
//! et ses touches, les gestes ; et ses états — la première attente, la panne, la pile vide, « votre
//! bibliothèque seulement », un jugement qui n'a pas été gardé.
use gpui::{AnyElement, Context, Div, SharedString, Window, div, prelude::*, px};
use tentacle_gpui_kit::components::{self, Button, ButtonVariant, title};
use tentacle_gpui_kit::theme::{self, TitleSize, extract, film};
use tentacle_gpui_kit::{bench, i18n, page, route, session};

use super::RefinePage;
use super::card::{RADIUS, face, text};
use super::chrome::{card_width, controls, counts, legend};
use super::session::key_of;
use super::side::words;
use crate::reco::switch::{RecoSection, section_switch};

/// Les cartes visibles, et ce que chaque rang perd : 16 points plus bas, 6 % plus petite, 28 % plus pâle.
const SHOWN: usize = 3;
const STEP: (f32, f32, f32) = (16.0, 0.06, 0.28);
/// L'écart des trois colonnes, et la largeur sous laquelle les touches passent sous les gestes.
const GAP: f32 = 40.0;
const LEGEND_FROM: f32 = 860.0;

impl RefinePage {
    /// Les couleurs de l'affiche du dessus ; celles des suivantes se lisent d'avance.
    fn dress(&mut self, cx: &mut Context<Self>) {
        let posters: Vec<Option<String>> = self.visible().take(SHOWN).map(|card| text(card, "posterUrl")).collect();
        match posters.first() {
            Some(top) => film::show(top.as_deref(), cx),
            None if page::speaks() && self.deck.loaded => film::clear(cx),
            None => {}
        }
        let next: Vec<String> = posters
            .into_iter()
            .flatten()
            .filter(|url| extract::known(url).is_none())
            .collect();
        if !next.is_empty() && self.skins.is_none() {
            let reading = extract::stream(next, cx, |_, _| {});
            self.skins = Some(cx.spawn(async move |page, cx| {
                reading.await;
                let _ = page.update(cx, |page, _| page.skins = None);
            }));
        }
    }

    fn stack(&mut self, width: f32, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let (dx, dy) = self.top_offset(window, cx);
        // La carte du dessus s'en va : celles de dessous montent d'un rang.
        let lift = self.lift();
        let height = width * 1.5;
        let count = SHOWN + usize::from(lift > 0.0);
        let cards: Vec<_> = self.visible().take(count).cloned().collect();
        let mut stack = div().relative().flex_none().w(px(width)).h(px(height));
        for (depth, card) in cards.iter().enumerate().rev() {
            if depth == 0 {
                let top = div()
                    .absolute()
                    .left(px(dx as f32))
                    .top(px(dy as f32))
                    .cursor_pointer()
                    .children(bench::probe("refine.top"))
                    .child(face(card, width))
                    .children(super::drag::stamps((dx, dy)));
                stack = stack.child(self.grab(top, cx));
                continue;
            }
            let rank = depth as f32 - lift;
            let scale = 1.0 - rank * STEP.1;
            let (w, h) = (width * scale, height * scale);
            stack = stack.child(
                div()
                    .absolute()
                    .left(px((width - w) / 2.0))
                    .top(px((height - h) / 2.0 + rank * STEP.0))
                    .opacity((1.0 - rank * STEP.2).clamp(0.0, 1.0))
                    .child(face(card, w)),
            );
        }
        stack.into_any_element()
    }

    /// L'en-tête : les deux sections, et ce qu'on a déjà jugé.
    fn head(&self) -> Div {
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(px(14.0))
            .child(section_switch(RecoSection::Refine))
            .child(counts(self))
    }

    /// La pile, entre ses mots et ses touches.
    fn trio(&mut self, room: f32, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let width = card_width(window);
        let beside = room >= LEGEND_FROM;
        let side = if beside {
            (room - width) / 2.0 - GAP
        } else {
            room - width - GAP
        };
        let stack = if self.deck.loaded {
            self.stack(width, window, cx)
        } else {
            components::skeleton("refine-skeleton", px(width), px(width * 1.5), px(RADIUS)).into_any_element()
        };
        let top = self.visible().next();
        let words = top.map(|card| {
            let verso = self.versos.get(&key_of(card)).and_then(Option::as_ref);
            words(card, verso, self.info_open, side)
        });
        div()
            .relative()
            .min_h(px(width * 1.5))
            .flex()
            .items_center()
            .gap(px(GAP))
            .child(div().w(px(side)).flex_none().children(words))
            // La place de la pile : elle-même se dessine en dernier, une affiche qu'on tire passe devant tout.
            .child(div().w(px(width)).flex_none())
            .children(beside.then(|| div().flex_1().min_w_0().child(legend(true))))
            .child(div().absolute().left(px(side + GAP)).top_0().child(stack))
            .into_any_element()
    }

    /// Un état à la place de la pile : un titre, une phrase, un geste.
    fn state(&self, heading: &str, body: Option<&str>, action: Button, room: f32) -> AnyElement {
        let p = theme::palette();
        div()
            .py(px(56.0))
            .child(
                title(i18n::tr(heading), TitleSize::D1)
                    .max_width(px(room))
                    .lines(2)
                    .color(p.text_primary),
            )
            .children(body.map(|body| {
                div()
                    .mt(px(14.0))
                    .max_w(px(560.0))
                    .text_size(px(16.5))
                    .line_height(px(25.0))
                    .text_color(p.text_secondary)
                    .child(i18n::tr(body))
            }))
            .child(div().mt(px(24.0)).flex().child(action))
            .into_any_element()
    }

    /// Ce qu'il faut savoir de la pile : à quoi elle sert, et pourquoi elle ne sort pas de la bibliothèque.
    fn note(&self, cx: &Context<Self>) -> Div {
        // En connexion directe la pile ne sort pas de la bibliothèque, et aucune clé TMDB n'est en cause (F-22).
        let direct = session::view(cx).is_some_and(|view| view.mode == tentacle_client::SessionMode::Direct);
        let key = match (direct, self.tmdb) {
            (true, _) => "swipe:libraryOnlyBodyDirect",
            (false, false) => "swipe:libraryOnlyBody",
            (false, true) => "swipe:subtitle",
        };
        div()
            .max_w(px(640.0))
            .text_center()
            .text_size(px(14.0))
            .line_height(px(21.0))
            .text_color(theme::palette().text_tertiary)
            .child(i18n::tr(key))
    }

    pub(super) fn body(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        self.dress(cx);
        let p = theme::palette();
        let room = f32::from(page::width(window) - page::PAD_LEFT - page::PAD_RIGHT);
        let empty = self.deck.loaded && self.visible().next().is_none();
        let undo = !self.deck.history.is_empty();
        let main = if self.failed {
            let retry = Button::new("refine.retry", i18n::tr("swipe:retry"))
                .variant(ButtonVariant::Solid)
                .on_click(cx.listener(|page, _: &gpui::ClickEvent, _, cx| {
                    page.failed = false;
                    page.refill(cx);
                    cx.notify();
                }));
            self.state("swipe:errorTitle", None, retry, room)
        } else if empty && self.gesture.gone.is_none() {
            let back = Button::new("refine.backToReco", i18n::tr("swipe:emptyCta"))
                .variant(ButtonVariant::Solid)
                .on_click(|_, _, cx| route::replace(crate::reco::switch::RECO_PATH, cx));
            self.state("swipe:emptyTitle", Some("swipe:emptyBody"), back, room)
        } else {
            self.trio(room, window, cx)
        };
        let failed_save = self.save_failed.then(|| {
            div()
                .px(px(16.0))
                .py(px(9.0))
                .rounded(px(12.0))
                .bg(p.status_error_bg)
                .text_size(px(14.0))
                .line_height(px(20.0))
                .text_color(p.status_error_fg)
                .child(i18n::tr("swipe:saveFailed"))
        });
        let gestures = (!self.failed && (!empty || undo)).then(|| controls(!empty, undo, cx));
        // Une petite fenêtre garde ses gestes à l'écran.
        let air = if page::height(window) < px(720.0) { 18.0 } else { 34.0 };
        let root = div().id(SharedString::from("refine-body"));
        super::drag::listeners(root, card_width(window), cx)
            .relative()
            .children(bench::probe("refine"))
            .min_h(page::height(window))
            .pt(page::TOP)
            .pl(page::PAD_LEFT)
            .pr(page::PAD_RIGHT)
            .pb(px(40.0))
            .flex()
            .flex_col()
            .child(self.head())
            .child(div().mt(px(air)).child(main))
            .child(
                div()
                    .mt(px(air))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(18.0))
                    .children(failed_save)
                    .children(gestures)
                    .children((!self.failed && !empty).then(|| self.note(cx)))
                    .children((!self.failed && !empty && room < LEGEND_FROM).then(|| legend(false))),
            )
            .into_any_element()
    }
}
