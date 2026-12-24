//! La NAVIGATION de la racine — la règle de l'arrivée de CEF (`AnimatedRoutes`, `AnimatedOutlet`,
//! `RouteExit`, `routeKeys.ts`, `pageSettled.ts`), et l'instantané (D-7, D-8) :
//!
//! - **une autre page** (la clé de transition change : `route::is_another_page`) : la page d'arrivée
//!   naît DANS L'IMAGE du clic, sous la page quittée qui tient l'écran jusqu'à ce que l'arrivée soit
//!   prête — ses PREMIERS chargements (pas un rafraîchissement, pas une image, rien de la page
//!   quittée), puis ses images À L'ÉCRAN — ou jusqu'à ce que la page dise elle-même qu'elle l'est
//!   (`page::claim_arrival`, la fiche) ; 1 500 ms au plus ; elle s'efface alors par-dessus (120 ms) ;
//! - **la même page** (même section : une rubrique des réglages, un filtre) : remplacée d'un coup,
//!   sans sortie ; une page GARDÉE (`route::keep_in_place`, la recherche qui suit la frappe) n'est
//!   même pas reconstruite : elle est réveillée et relit l'adresse ;
//! - **le lecteur** n'entre pas dans cette transition : on y va et on en sort par un voyage (`voyage`), ou d'un coup.
use std::time::{Duration, Instant};

use gpui::{Context, Window, px};
use tentacle_gpui_kit::paint::ambient;
use tentacle_gpui_kit::route::{self, Chrome};
use tentacle_gpui_kit::{activity, images, page, theme};

use crate::app::{Leaving, ShellRoot, build_page, shell_backdrop};
use crate::nav_clock;
use crate::page_host::PageHost;
use crate::page_layers::place_for;
use crate::settle::{PAGE_HOLD_DATA, PAGE_HOLD_IMAGES, SettleState};
use crate::transition::Exit;

/// Rien ne retient une page quittée au-delà (`HOLD_GUARD_MS` du web) : ni une page qui ne dit jamais
/// qu'elle est prête, ni une demande sans fin.
pub const HOLD_GUARD: Duration = PAGE_HOLD_DATA
    .saturating_add(PAGE_HOLD_IMAGES)
    .saturating_add(Duration::from_millis(200));

/// D'une adresse à l'autre, l'arrivée remplace-t-elle la page d'un coup (sans tenue ni fondu) ?
fn swaps(from: &str, to: &str) -> bool {
    let player = |path: &str| route::group_key(path) == route::PLAYER_GROUP;
    !route::is_another_page(from, to) || player(from) || player(to)
}

impl ShellRoot {
    /// La route a changé : la page d'arrivée naît, celle qu'on quitte tient l'écran le temps de sa sortie.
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
        // Plus de film, jusqu'à ce que la page qui naît dise le sien. Le lecteur garde celui d'où l'on
        // vient : c'est le film qu'il joue.
        if route::chrome(cx) != Chrome::Stage {
            theme::film::clear(cx);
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
        let holding = self
            .leaving
            .as_ref()
            .is_some_and(|leaving| matches!(leaving.exit, Exit::Holding(_)));
        nav_clock::born(route::navigated_at(cx), swap && !holding);
        self.page_born_in_draw = true;
        let left = std::mem::replace(&mut self.page, arriving);
        images::step_back(left.entity_id().as_u64(), cx);
        let (was_shell, was_stage) = (self.chrome == Chrome::Shell, self.chrome == Chrome::Stage);
        self.chrome = route::chrome(cx);
        match self.leaving.as_mut() {
            // La page quittée tient encore l'écran (l'arrivée d'avant ne s'est jamais montrée) :
            // c'est elle qu'on voit, elle reste ; l'arrivée change dessous.
            // Une autre arrivée pendant la tenue : elle se prépare à son tour (son calme repart),
            // mais le garde-fou court TOUJOURS depuis le début de la sortie (`RouteExit.tsx` :
            // `HOLD_GUARD_MS` posé quand la page quitte, jamais relancé). Relancé à chaque
            // navigation, deux remplacements qui se renvoyaient la balle tenaient la page quittée
            // — et la transition — pour toujours (besoin de `comptes`, 23/11).
            Some(leaving) if self.voyage.is_none() && matches!(leaving.exit, Exit::Holding(_)) => {
                leaving.exit = Exit::Holding(SettleState::new(Instant::now()));
            }
            _ if swap => {
                self.leaving = None;
                page::set_transition_busy(false, cx);
            }
            _ => {
                self.leaving = Some(Leaving {
                    page: left,
                    was_shell,
                    was_stage,
                    place: left_place,
                    bled: left_bled,
                    backdrop: left_backdrop,
                    exit: Exit::Holding(SettleState::new(Instant::now())),
                    since: Instant::now(),
                });
                page::set_transition_busy(true, cx);
            }
        }
    }

    /// Fait avancer la sortie de la page quittée ; rend son opacité tant qu'elle est à l'écran.
    pub(crate) fn advance_exit(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<f32> {
        let leaving = self.leaving.as_mut()?;
        let now = Instant::now();
        if let Exit::Holding(settle) = &mut leaving.exit {
            let owner = self.page.entity_id().as_u64();
            let images_pending = images::loading_on_screen(owner, cx) + usize::from(images::about_to_ask(owner, cx));
            settle.advance(now, activity::page_first_loads(), images_pending);
            nav_clock::held_frame();
            if settle.has_data() {
                nav_clock::data(settle.data_by_cap, images_pending);
            }
            let claim = page::claimed_arrival(cx);
            let ready = now - leaving.since >= HOLD_GUARD || claim.map_or(settle.settled, |claim| claim.ready);
            // Le voyage n'attend pas ce verdict pour bouger : il montre la page dans son cadre dès qu'il tombe.
            if self.voyage.is_some() {
                return self.advance_voyage(ready, window, cx).then_some(1.0);
            }
            if ready {
                nav_clock::reveal();
                // L'arrivée se montre POSÉE : ses fondus d'image sont menés à terme, ses entrées
                // restent coupées le temps du fondu (`page::entrances_blocked`).
                images::settle_fades(cx);
                page::set_revealed(cx);
                // Une chorégraphie d'arrivée (le vol de l'affiche) part de ce signal.
                PageHost::wake(&self.page, cx);
                // Quelque chose couvre déjà l'écran, ou le système demande moins d'animations : d'un coup.
                if claim.is_some_and(|claim| claim.instant) || tentacle_gpui_kit::device::reduced_motion() {
                    self.leaving = None;
                    page::set_transition_busy(false, cx);
                    nav_clock::gone();
                    return None;
                }
                leaving.exit = Exit::Fading(now);
            }
        }
        match leaving.exit.opacity(now) {
            Some(opacity) => {
                window.request_animation_frame();
                Some(opacity)
            }
            None => {
                self.leaving = None;
                page::set_transition_busy(false, cx);
                nav_clock::gone();
                None
            }
        }
    }

    /// Depuis quand la page quittée attend l'arrivée (`None` : rien n'attend).
    pub(crate) fn held_since(&self) -> Option<Instant> {
        if self.voyage.as_ref().is_some_and(|voyage| voyage.ready()) {
            return None;
        }
        self.leaving
            .as_ref()
            .filter(|leaving| matches!(leaving.exit, Exit::Holding(_)))
            .map(|leaving| leaving.since)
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
