//! Le DESSIN de la carte : son image et ses marqueurs (`face`), son volet quand elle s'ouvre dans sa rangée
//! (`open`), sa bande-annonce, sa légende. Tout dans la portée de SON film (`Scope::Film`) : une carte est
//! son territoire, même quand la page est aux couleurs d'un autre.
use gpui::{
    AnyElement, App, ClickEvent, Context, Div, IntoElement, Pixels, Render, SharedString, Size, Stateful, Window, div,
    prelude::*, px, size,
};

use super::card::TitleCard;
use super::frame::{FrameSpec, card_frame};
use super::open::flap;
use super::tray::{Click, TrayAction};
use crate::motion::lean;
use crate::ribbon::{Ribbon, RibbonLook};
use crate::theme::{self, Scope, extract};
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
    fn plain_face(&mut self, rest: Size<Pixels>, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let lift = self.lift.value(theme::ease_out());
        let reveal = self.reveal.value(theme::ease_out());
        if self.lift.is_running() || self.reveal.is_running() {
            window.request_animation_frame();
        }
        let still = self.still();
        let zoom = if still { 0.0 } else { lift };
        let mut layers = self.picture(rest, Self::picture_corners(0.0), zoom, window, cx);
        layers.extend(self.lit());
        layers.extend(self.dressed(rest, window, cx));
        // Au survol les marqueurs cèdent la place : une information à la fois sur la carte visée.
        layers.extend(self.marks(1.0 - reveal));
        // Une vignette : la vidéo remplit son image, sous son plateau qui ne bouge pas.
        if self.landscape() {
            layers.extend(self.video_layer(window, cx));
        }
        layers.extend(self.hover_layers(reveal, window, cx));
        if self.landscape() {
            layers.extend(self.sound_layer(f32::from(rest.width), cx));
        }
        // Une vignette ne se lève pas : son image grandit dans son cadre (`.wide`). Une carte tranquille ne fait ni
        // l'un ni l'autre : son liseré seulement.
        let hover = if self.landscape() && !still { 0.0 } else { lift };
        card_frame(
            FrameSpec {
                size: rest,
                hover,
                rises: !still,
                opacity: 1.0,
            },
            layers,
        )
    }

    /// Une affiche qui s'ouvre : elle ne bouge pas, son volet se découvre à sa droite.
    fn open_face(&mut self, rest: Size<Pixels>, window: &mut Window, cx: &mut Context<Self>) -> Div {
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
            .children(self.picture(rest, Self::picture_corners(open), 0.0, window, cx))
            .children(self.dressed(rest, window, cx))
            .children(self.marks(1.0));
        let face = div()
            .absolute()
            .top_0()
            .left_0()
            .w(whole.width)
            .h(whole.height)
            .rounded(theme::RADIUS_LG)
            .when(open > 0.0, |face| face.bg(flap::ground()));
        // L'image devient la vidéo ; elle remplit la carte, sans rien devant que le titre et les gestes.
        let film = self.film(window, cx);
        let video = self.video_layer(window, cx);
        let sound = self.sound_layer(f32::from(whole.width), cx);
        // Le volet n'existe que pour la carte ouverte (ou qui se referme).
        let flap = (open > 0.001).then(|| {
            let width = f32::from(self.open_width() - rest.width);
            let parts = self.flap_parts(width, window, cx);
            let flap = flap::flap(&self.model, (width, f32::from(rest.height)), parts, film, window);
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
        face.child(image).children(video).children(flap).children(sound)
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
        // La bande-annonce passe sous les gestes de la carte ; au-dessus d'une grille, elle couvre des colonnes
        // entières et porte les mêmes gestes, à la même place.
        let floating = (!self.plays_in_place(cx) && self.playing(cx) > 0.001).then(|| {
            let reveal = self.reveal.value(theme::ease_out());
            let controls = self.hover_layers(reveal, window, cx);
            self.floating_layer(rest, controls, window, cx)
        });
        let floating = floating.flatten();
        if floating.is_none() {
            self.mini_gone(window, cx);
        }
        self.watch_hidden(cx);
        self.watch_rest(cx);
        self.relocate_pointer(window, cx);
        let context_menu = self.context_menu_layer(cx);
        let face = if opens {
            self.open_face(rest, window, cx)
        } else {
            let face = self.plain_face(rest, window, cx);
            // En absolu, comme l'image qu'il porte : dans le flux, il se poserait SOUS la légende.
            div().absolute().top_0().left_0().child(lean::card(&key, face))
        };
        // Le cadre dit sa place dans la fenêtre : la bande-annonce s'y ancre, et un titre peint à l'écran
        // se fait préparer par le serveur (`preview::warm`).
        let anchor = self.anchor.clone();
        // Une carte tranquille ne fait préparer que le titre qu'on vise : on en voit cent sans en regarder une.
        let subject = self.aims_at().filter(|_| !self.still() || self.hovered);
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
        let layers = [Some(probe.into_any_element()), Some(face.into_any_element()), halo];
        let layers = layers.into_iter().chain([floating, context_menu]).flatten();
        let layers: Vec<AnyElement> = layers.collect();
        let surface = div()
            .id(SharedString::from(format!("card-{key}")))
            .when(self.leads_somewhere(), |card| card.cursor_pointer());
        let surface = self.listen(surface, cx).children(bench::probe(format!("card.{key}")));
        let base = if self.in_grid() {
            // Dans une grille, sa place reste une colonne : c'est sa surface qui s'élargit, et la ligne qui s'écarte.
            // L'hôte qui écrit la légende déplace lui-même le tout (`cards::aside`).
            let hosted = self.outside.as_ref().is_some_and(|outside| outside.face.bare);
            let (left, seen) = if hosted { (0.0, 1.0) } else { self.drift(cx) };
            let surface = surface.absolute().top_0().left_0().bottom_0().w(whole.width);
            div()
                .id(SharedString::from(format!("card-seat-{key}")))
                .left(px(left))
                .w(rest.width)
                .opacity(seen)
                .when(seen <= 0.001, |card| card.invisible())
                .child(surface)
        } else {
            surface.w(whole.width)
        };
        base.relative()
            .child(self.laid_probe())
            .flex_none()
            // La place de l'image (posée en absolu par-dessus), puis l'écart de la légende — en
            // REMBOURRAGE : une marge du premier enfant fusionnerait avec celle d'un parent bloc.
            .pt(rest.height + px(10.0))
            .child(
                div()
                    .w(rest.width)
                    .children(self.under_ribbon())
                    .child(self.caption_words(window, cx)),
            )
            .children(layers)
    }

    /// Le pointeur sur la carte : survol, mouvements, molette, clics.
    fn listen(&self, card: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        card
            // Le survol tient malgré une touche (la référence ne le retire jamais au clavier).
            .hover_listener_mode(gpui::HoverListenerMode::InputModalityIndependent)
            .on_hover(cx.listener(|card, hovered: &bool, window, cx| {
                if !*hovered || !card.sleeps(cx) {
                    card.hover_changed(false, *hovered, window, cx);
                }
                if !hovered {
                    card.lean(None, window, cx);
                }
            }))
            .on_mouse_move(cx.listener(|card, event: &gpui::MouseMoveEvent, window, cx| {
                if super::pointer::hover_returns(event, card.card_hover || card.mini_hover, window, cx)
                    || card.wakes(cx)
                {
                    card.hover_changed(false, true, window, cx);
                }
                card.pointer_moved(event.position, cx);
                card.lean(Some(event.position), window, cx);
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
