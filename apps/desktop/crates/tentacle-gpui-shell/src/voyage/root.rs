//! LA RACINE mène le voyage : elle le lance avec la navigation, l'avance à chaque image, et dit à la page d'arrivée
//! quand se montrer, puis quand monter le reste d'elle-même.
use std::time::Instant;

use gpui::{Context, Pixels, Window};
use tentacle_gpui_kit::motion::homecoming;
use tentacle_gpui_kit::{arrival, images, page, route, theme};

use super::Leg;
use super::log::Log;
use crate::app::ShellRoot;
use crate::nav_clock;
use crate::page_host::PageHost;

impl ShellRoot {
    /// Une navigation : son voyage, s'il y en a un. Avant de construire la page d'arrivée, qui le demande.
    pub(crate) fn sail(&mut self, from: &str, to: &str, left: u64, window: &Window, cx: &mut Context<Self>) {
        let leg = Leg {
            from,
            to,
            visits: (left, route::visit_id(cx)),
            alive: route::visits(cx),
            left: arrival::take_picture(),
            strip: arrival::take_strip(),
        };
        let now = self.voyage.take();
        self.voyage = self.origins.sail(leg, now, window, cx);
        arrival::set_sailing(self.voyage.is_some());
        arrival::set_strip_flies(self.voyage.as_ref().is_some_and(|voyage| voyage.strip.is_some()));
    }

    /// Le profil choisi se range en avatar : l'app monte autour. Avancé avant que rien ne le lise.
    pub(crate) fn advance_homecoming(&mut self, aside: Pixels, window: &mut Window) {
        let playing = homecoming::now().is_some();
        homecoming::advance(crate::nav_places::of("nav-face"), aside, window);
        if playing {
            self.home_log
                .get_or_insert_with(|| Log::new("le portrait devient l'avatar"))
                .note(Instant::now());
        } else if let Some(log) = self.home_log.take() {
            log.write();
        }
    }

    /// Une image de plus. `ready` : la page d'arrivée peut se montrer. Rend faux quand on est arrivé.
    pub(crate) fn advance_voyage(&mut self, ready: bool, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(voyage) = &mut self.voyage else {
            return false;
        };
        if ready && !voyage.ready() {
            nav_clock::reveal();
            images::settle_fades(cx);
            voyage.arrives();
        }
        let on = voyage.advance(Instant::now(), window);
        if voyage.settles() {
            // Ce que la page d'arrivée gardait pour après (ses sections) : plus rien ne bouge.
            page::set_revealed(cx);
            PageHost::wake(&self.page, cx);
        }
        // Les couleurs de la page d'arrivée sont les siennes d'emblée : le voyage fait déjà le passage.
        theme::live::finish(cx);
        if on {
            window.request_animation_frame();
            return true;
        }
        voyage.land();
        // L'image d'un film n'est à personne d'autre : elle quitte la carte graphique.
        if let Some(picture) = voyage.picture.take().filter(|picture| picture.film) {
            cx.drop_image(picture.image, Some(window));
        }
        arrival::set_strip_flies(false);
        self.voyage = None;
        self.leaving = None;
        page::set_transition_busy(false, cx);
        nav_clock::gone();
        false
    }
}
