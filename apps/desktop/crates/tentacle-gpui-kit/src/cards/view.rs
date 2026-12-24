//! Le DESSIN de la carte : son image et ses marqueurs (`face`), son volet quand elle s'ouvre dans sa rangée
//! (`open`), sa bande-annonce, sa légende. Tout dans la portée de SON film (`Scope::Film`) : une carte est
//! son territoire, même quand la page est aux couleurs d'un autre.
use gpui::{
    AnyElement, App, ClickEvent, Context, Div, IntoElement, Pixels, Render, SharedString, Size, Stateful, Window, div,
    prelude::*, px, size,
};

use super::caption::{card_title, grid_caption, landscape_caption, row_caption, search_caption};
use super::card::{CardCaption, TitleCard};
use super::frame::{FrameSpec, card_frame};
use super::open::flap;
use super::tray::{Click, TrayAction};
use crate::components::{self, TitleSize};
use crate::ribbon::{Ribbon, RibbonLook};
use crate::theme::{self, Scope, WEIGHT_650, WEIGHT_SEMIBOLD, extract};
use crate::{bench, comeback};

impl TitleCard {
    pub(super) fn click(entity: &gpui::Entity<Self>, action: TrayAction) -> Click {
        let entity = entity.clone();
        Box::new(move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
            entity.update(cx, |card, cx| card.act(action, window, cx));
        })
    }

    /// La taille de l'image au repos.
    pub(super) fn rest_size(&self) -> Size<Pixels> {
        let height = if self.landscape() {
            self.width * 9.0 / 16.0
        } else {
            self.width * 1.5
        };
        size(self.width, height)
    }

    /// Une affiche de grille, ou une vignette : l'image, ses marqueurs, son plateau au survol.
    fn plain_face(&self, rest: Size<Pixels>, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let lift = self.lift.value(theme::ease_out());
        let reveal = self.reveal.value(theme::ease_out());
        if self.lift.is_running() || self.reveal.is_running() {
            window.request_animation_frame();
        }
        let mut layers = self.picture(rest, Self::picture_corners(0.0), lift);
        // Au survol les marqueurs cèdent la place : une information à la fois sur la carte visée.
        layers.extend(self.marks(1.0 - reveal));
        layers.extend(self.hover_layers(reveal, window, cx));
        // Une vignette ne se lève pas : son image grandit dans son cadre (`.wide`).
        let hover = if self.landscape() { 0.0 } else { lift };
        card_frame(
            FrameSpec {
                size: rest,
                hover,
                opacity: 1.0,
            },
            layers,
        )
    }

    /// Une affiche qui s'ouvre : elle ne bouge pas, son volet se découvre à sa droite.
    fn open_face(&self, rest: Size<Pixels>, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let open = self.open.value(theme::ease_out());
        if self.open.is_running() {
            window.request_animation_frame();
        }
        let whole = size(rest.width + self.opened(), rest.height);
        let image = div()
            .absolute()
            .top_0()
            .left_0()
            .w(rest.width)
            .h(rest.height)
            .children(self.picture(rest, Self::picture_corners(open), 0.0))
            .children(self.marks(1.0));
        let face = div()
            .absolute()
            .top_0()
            .left_0()
            .w(whole.width)
            .h(whole.height)
            .rounded(theme::RADIUS_LG)
            .when(open > 0.0, |face| face.bg(flap::ground()));
        // Le volet n'existe que pour la carte ouverte (ou qui se referme).
        let flap = (open > 0.001).then(|| {
            let width = f32::from(self.open_width() - rest.width);
            let parts = self.flap_parts(width, window, cx);
            let flap = flap::flap(&self.model, (width, f32::from(rest.height)), parts, window);
            div()
                .absolute()
                .top_0()
                .left(rest.width)
                .w(self.opened())
                .h(rest.height)
                .overflow_hidden()
                .opacity(flap::reveal(open))
                .child(flap)
        });
        face.children(flap).child(image)
    }

    /// La légende, sous l'image.
    fn caption_words(&self) -> Div {
        let p = theme::palette();
        let (title, words): (_, Vec<String>) = if self.landscape() {
            (
                card_title(&self.model),
                landscape_caption(&self.model).into_iter().collect(),
            )
        } else {
            let words = match self.caption {
                CardCaption::Row => row_caption(&self.model).into_iter().collect(),
                CardCaption::Grid | CardCaption::Grand => grid_caption(&self.model),
                CardCaption::Search => vec![search_caption(&self.model)],
            };
            (card_title(&self.model), words)
        };
        let (points, weight) = if self.landscape() {
            (15.0, WEIGHT_650)
        } else {
            (14.0, WEIGHT_SEMIBOLD)
        };
        let grand = !self.landscape() && self.caption == CardCaption::Grand;
        let name = if grand {
            // `clamp(26px, 2.7vw, 40px)`.
            let points = (self.window_width * 0.027).clamp(26.0, 40.0);
            let name = components::title(title, TitleSize::D2)
                .points(px(points))
                .max_width(self.width)
                .lines(2);
            div().pt(px(6.0)).pb(px(4.0)).text_color(p.text_primary).child(name)
        } else {
            div()
                .text_size(px(points))
                .line_height(px(20.0))
                .font_weight(weight)
                .text_color(p.text_primary)
                .truncate()
                .child(title)
        };
        div().w(self.width).child(name).children((!words.is_empty()).then(|| {
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .text_size(px(13.0))
                .line_height(px(20.0))
                .text_color(p.text_tertiary)
                .children(words.into_iter().map(|text| div().truncate().child(text)))
        }))
    }

    /// Le ruban d'une vignette, sous son image : la part vue, ou le film entier.
    fn under_ribbon(&self) -> Option<Div> {
        if !self.landscape() {
            return None;
        }
        let percent = self.model.progress_percent;
        let ribbon = Ribbon::new(self.ribbon_source()).look(RibbonLook::Thin);
        let started = !self.is_watched() && percent >= 1.0;
        let ribbon = if started {
            ribbon.progress((percent / 100.0) as f32)
        } else {
            ribbon
        };
        Some(div().mb(px(9.0)).child(ribbon))
    }

    fn draw(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Stateful<Div> {
        let rest = self.rest_size();
        let key = self.model.key.clone();
        self.window_width = f32::from(window.viewport_size().width);
        self.page_area = crate::page::bounds(window);
        if let Some(drive) = self.preview.as_mut() {
            drive.window = Some(window.window_handle());
        }
        // Les zones des commandes se relèvent à chaque dessin (`hover_group::control_zone`).
        self.controls.set([None; 2]);
        let opens = self.opens(cx);
        let whole = if opens {
            size(rest.width + self.opened(), rest.height)
        } else {
            rest
        };
        // La bande-annonce : dans la carte, ou au-dessus de la grille (la carte reste dessous).
        let in_place = self.plays_in_place(cx);
        let mini = self.mini_state();
        let cover = mini
            .filter(|_| in_place)
            .and_then(|state| self.cover_layer(state, whole, window, cx));
        let floating = mini
            .filter(|_| !in_place)
            .and_then(|state| self.mini_layer(state, rest, window, cx));
        if floating.is_none() {
            self.mini_gone(window, cx);
        }
        self.watch_hidden(cx);
        self.relocate_pointer(window, cx);
        let still = self.still_layer(window, cx);
        let context_menu = self.context_menu_layer(cx);
        let face = if opens {
            self.open_face(rest, window, cx)
        } else {
            self.plain_face(rest, window, cx)
        };
        // Le cadre dit sa place dans la fenêtre : la bande-annonce s'y ancre, et un titre peint à l'écran
        // se fait préparer par le serveur (`preview::warm`).
        let anchor = self.anchor.clone();
        let subject = super::preview::subject::of_card(&self.model);
        let probe = gpui::canvas(
            move |bounds, window, cx| {
                anchor.set(Some(bounds));
                if let Some(subject) = &subject {
                    crate::carry::bound(bounds, super::preview::warm::region(window.viewport_size()), window);
                    super::preview::warm::seen(subject, bounds, window.viewport_size(), cx);
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .w(whole.width)
        .h(whole.height);
        let halo = comeback::ring(&self.model.item.id, theme::RADIUS_LG, cx).map(|halo| {
            let place = div().absolute().top_0().left_0().w(rest.width).h(rest.height);
            place.child(halo).into_any_element()
        });
        let layers: Vec<AnyElement> = [
            Some(probe.into_any_element()),
            Some(face.into_any_element()),
            cover,
            halo,
        ]
        .into_iter()
        .flatten()
        .chain([still, floating, context_menu].into_iter().flatten())
        .collect();
        self.listen(div().id(SharedString::from(format!("card-{key}"))), cx)
            .relative()
            .children(bench::probe(format!("card.{key}")))
            .child(self.laid_probe())
            .w(whole.width)
            .flex_none()
            .cursor_pointer()
            // La place de l'image (posée en absolu par-dessus), puis l'écart de la légende — en
            // REMBOURRAGE : une marge du premier enfant fusionnerait avec celle d'un parent bloc.
            .pt(rest.height + px(10.0))
            .child(
                div()
                    .w(rest.width)
                    .children(self.under_ribbon())
                    .child(self.caption_words()),
            )
            .children(layers)
    }

    /// Le pointeur sur la carte : survol, mouvements, molette, clics.
    fn listen(&self, card: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        card
            // Le survol tient malgré une touche (la référence ne le retire jamais au clavier).
            .hover_listener_mode(gpui::HoverListenerMode::InputModalityIndependent)
            .on_hover(cx.listener(|card, hovered: &bool, window, cx| card.hover_changed(false, *hovered, window, cx)))
            .on_mouse_move(cx.listener(|card, event: &gpui::MouseMoveEvent, window, cx| {
                if super::pointer::hover_returns(event, card.card_hover || card.mini_hover, window, cx) {
                    card.hover_changed(false, true, window, cx);
                }
                card.pointer_moved(event.position, cx);
            }))
            .on_scroll(cx.listener(|card, event: &gpui::ScrollEvent, _, cx| card.wheel_turned(event.position, cx)))
            // L'appui prépare déjà la fiche : le temps d'un clic gagné, quand on n'a pas survolé.
            .on_mouse_down(
                gpui::MouseButton::Left,
                cx.listener(|card, _: &gpui::MouseDownEvent, _, cx| card.prefetch_on_press(cx)),
            )
            .on_click(cx.listener(|card, _: &ClickEvent, _, cx| card.open(cx)))
            .on_mouse_down(
                gpui::MouseButton::Right,
                cx.listener(|card, event: &gpui::MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    card.open_context_menu(event.position, cx);
                }),
            )
    }
}

impl Render for TitleCard {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Sa peau vient de son affiche (la même image que la fiche et l'aperçu) ; pas encore vue : la page.
        let poster = self.model.poster_url.as_deref().and_then(extract::known);
        let skin = poster.or_else(|| self.model.banner_url.as_deref().and_then(extract::known));
        match skin {
            Some(skin) => theme::scoped(Scope::Film(skin), || self.draw(window, cx)).into_any_element(),
            None => self.draw(window, cx).into_any_element(),
        }
    }
}
