//! La NAVIGATION de la racine — la règle de l'arrivée de CEF (`AnimatedRoutes`, `AnimatedOutlet`,
//! `RouteExit`, `routeKeys.ts`, `pageSettled.ts`), et l'instantané (D-7, D-8) :
//!
//! - **une autre page** (la clé de transition change : `route::is_another_page`) : la page d'arrivée
//!   naît DANS L'IMAGE du geste et se voit à la suivante, serveur lent ou non — ce qu'on sait d'elle
//!   d'abord, le reste à sa place quand il vient. La page quittée s'efface par-dessus (120 ms) et ne
//!   prend plus rien ;
//! - **la même page** (même section : une rubrique des réglages, un filtre) : remplacée d'un coup,
//!   sans sortie ; une page GARDÉE (`route::keep_in_place`, la recherche qui suit la frappe) n'est
//!   même pas reconstruite : elle est réveillée et relit l'adresse ;
//! - **le lecteur** n'entre pas dans cette transition : on y va et on en sort par un voyage (`voyage`), ou d'un coup.
use std::time::Instant;

use gpui::{Context, Window, px};
use tentacle_gpui_kit::glass::Appearing;
use tentacle_gpui_kit::paint::ambient;
use tentacle_gpui_kit::route::{self, Chrome};
use tentacle_gpui_kit::{activity, images, page, theme};

use crate::app::{Leaving, ShellRoot, build_page, shell_backdrop};
use crate::nav_clock;
use crate::page_host::PageHost;
use crate::page_layers::place_for;
use crate::settle::Arriving;
use crate::transition::Exit;

/// D'une adresse à l'autre, l'arrivée remplace-t-elle la page d'un coup (sans fondu) ?
fn swaps(from: &str, to: &str) -> bool {
    let player = |path: &str| route::group_key(path) == route::PLAYER_GROUP;
    !route::is_another_page(from, to) || player(from) || player(to)
}

impl ShellRoot {
    /// La route a changé : la page d'arrivée naît, celle qu'on quitte s'efface par-dessus.
    pub(crate) fn follow_route(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Les gardes d'abord (sans session → la connexion) : la page d'une adresse refusée ne naît pas.
        route::apply_guards(cx);
        if route::generation(cx) == self.generation {
            return;
        }
        let next = route::current(cx);
        let previous = std::mem::replace(&mut self.route, next.clone());
        self.generation = route::generation(cx);
        // Une navigation referme le menu ouvert de la colonne.
        self.nav.update(cx, |nav, cx| {
            nav.close_menu(cx);
            cx.notify();
        });
        if route::stays_in_place(&previous, &next, cx) {
            route::take_no_exit(cx);
            // La page reste : elle relit l'adresse ; son défilement aussi.
            self.visit = route::visit_id(cx);
            nav_clock::born(route::navigated_at(cx), true);
            PageHost::wake(&self.page, cx);
            return;
        }
        // La page quittée garde sa place pendant sa sortie (pleine largeur, sous la colonne…).
        let left_place = place_for(self.chrome, page::own_scroll(cx).is_some(), page::bleeds(), window);
        self.scrolls.insert(self.visit, page::scroll_top(cx));
        let left_visit = self.visit;
        let came_back = route::visit_id(cx) < self.visit;
        self.visit = route::visit_id(cx);
        // Où l'on revient, une page retrouve ce qu'elle avait gardé et sait d'où l'on vient.
        tentacle_gpui_kit::comeback::navigated(previous.clone(), came_back, cx);
        let restored = self.scrolls.get(&self.visit).copied().unwrap_or(px(0.0));
        page::reset_scroll(restored, cx);
        // Ce que la page d'arrivée demandera en premier chargement, et ce qu'elle dira de son
        // arrivée, sont à ELLE : on ouvre son compte avant de la construire.
        page::begin_arrival(cx);
        activity::begin_page();
        // Son fond : celui de son habillage ; une page nue peut demander le sien en naissant.
        let left_backdrop = ambient::backdrop(cx);
        ambient::set_backdrop(shell_backdrop(route::chrome(cx)), cx);
        // Les couleurs d'avant restent, jusqu'à ce que la page qui naît dise les siennes. Le lecteur garde celles
        // d'où l'on vient : c'est le film qu'il joue.
        if route::chrome(cx) != Chrome::Stage {
            theme::film::leave(cx);
        }
        // Sa place, avant qu'elle naisse ; ses rangées ne sont plus celles d'avant.
        let left_bled = page::reset_bleed();
        page::set_place(place_for(route::chrome(cx), false, false, window));
        tentacle_gpui_kit::wheel::forget_tracks();
        // La carte devient la page, la page se replie dans sa carte (`voyage`).
        self.sail(&previous.path, &next.path, left_visit, window, cx);
        let arriving = build_page(window, cx);
        // Une navigation SANS sortie (un rideau couvre déjà l'arrivée) se remplace d'un coup.
        let no_exit = route::take_no_exit(cx);
        if no_exit {
            self.voyage = None;
        }
        let swap = self.voyage.is_none() && (no_exit || swaps(&previous.path, &next.path));
        nav_clock::born(route::navigated_at(cx), swap);
        self.page_born_in_draw = true;
        let left = std::mem::replace(&mut self.page, arriving);
        images::step_back(left.entity_id().as_u64(), cx);
        let (was_shell, was_stage) = (self.chrome == Chrome::Shell, self.chrome == Chrome::Stage);
        self.chrome = route::chrome(cx);
        if swap {
            // Du film à une page, d'un coup : le vrai verre de la colonne arrivait une image avant elle, posé sur la vidéo.
            if was_stage {
                (self.page_glass, self.column_glass) = (Appearing::Held, Appearing::Held);
            }
            (self.leaving, self.arriving) = (None, None);
            page::set_transition_busy(false, cx);
            return;
        }
        let now = Instant::now();
        crate::double_press::opened(came_back);
        self.arriving = Some(Arriving::new(now));
        page::set_transition_busy(true, cx);
        let sails = self.voyage.is_some();
        // En voyage, elle monte le reste d'elle-même une fois posée (`advance_voyage`).
        if !sails {
            page::set_revealed(cx);
        }
        // Quelque chose couvre déjà l'écran : d'un coup. Mouvement réduit : ce fondu court, et lui seul.
        if !sails && page::claimed_arrival(cx).is_some_and(|claim| claim.instant) {
            self.leaving = None;
        } else if sails || !self.leaving.as_ref().is_some_and(|leaving| leaving.exit.covers(now)) {
            self.leaving = Some(Leaving {
                page: left,
                was_shell,
                was_stage,
                place: left_place,
                bled: left_bled,
                backdrop: left_backdrop,
                exit: Exit::starting(now),
            });
        }
    }

    /// La page d'arrivée se remplit ; rend vrai quand elle est complète (ou qu'il n'y en a pas).
    fn follow_arrival(&mut self, now: Instant, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(arriving) = &mut self.arriving else {
            return true;
        };
        let owner = self.page.entity_id().as_u64();
        let images_pending = images::loading_on_screen(owner, cx) + usize::from(images::about_to_ask(owner, cx));
        let claimed = page::claimed_arrival(cx).map(|claim| claim.ready);
        let whole = arriving.advance(now, activity::page_first_loads(), images_pending, claimed);
        if arriving.posed() {
            images::settle_fades(cx);
        }
        if arriving.settle.has_data() {
            nav_clock::data(arriving.settle.data_by_cap, images_pending);
        }
        if whole {
            self.arriving = None;
            nav_clock::whole();
        } else {
            window.request_animation_frame();
        }
        whole
    }

    /// Fait avancer l'arrivée et la sortie ; rend l'opacité de la page quittée tant qu'elle est à l'écran.
    pub(crate) fn advance_exit(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<f32> {
        let now = Instant::now();
        let busy = self.leaving.is_some() || self.arriving.is_some();
        let whole = self.follow_arrival(now, window, cx);
        // Un voyage n'attend pas ce verdict pour bouger : il montre la page dans son cadre dès qu'il tombe.
        if self.voyage.is_some() {
            return self.advance_voyage(whole, window, cx).then_some(1.0);
        }
        let opacity = self.leaving.as_ref().and_then(|leaving| leaving.exit.opacity(now));
        match opacity {
            Some(opacity) => {
                if opacity < 1.0 {
                    nav_clock::reveal();
                }
                window.request_animation_frame();
            }
            None if self.leaving.take().is_some() => nav_clock::gone(),
            None => {}
        }
        if busy && whole && opacity.is_none() {
            page::set_transition_busy(false, cx);
        }
        opacity
    }

    /// Depuis quand la page d'arrivée attend de quoi se remplir (`None` : elle a tout).
    pub(crate) fn waiting_since(&self) -> Option<Instant> {
        if self.voyage.as_ref().is_some_and(|voyage| voyage.ready()) {
            return None;
        }
        self.arriving.map(|arriving| arriving.since)
    }
}

#[cfg(test)]
mod tests {
    use super::swaps;

    #[test]
    fn le_lecteur_et_la_meme_section_se_remplacent_d_un_coup() {
        assert!(swaps("/settings/playback", "/settings/languages"));
        assert!(swaps("/media/a", "/watch/a"));
        assert!(swaps("/watch/a", "/media/a"));
        assert!(!swaps("/", "/media/a"));
        assert!(!swaps("/", "/library/x"));
    }
}
