//! TENTACLE EST-IL DEVANT, et la main vise-t-elle vraiment ? (24/12, Damien : « j'ai envie de faire autre chose et
//! j'entends un film ».) Une bande-annonce lancée par un survol ne part, ne se demande et ne se prépare que si
//! `present` le dit et que la main ne fait pas que `passing` ; elle s'arrête net dès que `present` ne le dit plus. Rien de ce que l'utilisateur a lancé
//! lui-même ne passe par ici : ni un film, ni une bande-annonce choisie, ni la musique.
//!
//! Ce qui trompait l'app : macOS envoie les mouvements de la souris à une fenêtre même derrière une autre app et même
//! sous le Dock ; un délai déjà lancé ne se souciait de rien ; une vidéo demandée juste avant s'ouvrait après.
//!
//! - `rules` : pures, communes aux trois systèmes ;
//! - `watch` et `pointer_watch` : posés une fois dans la racine de la fenêtre principale ;
//! - `set_probe` : macOS seulement, « le clic d'ici tomberait-il sur nous ? » (le Dock recouvre sans rien dire).
pub mod rules;

use std::time::Instant;

use gpui::{
    App, AppContext, Context, DispatchPhase, Entity, Global, IntoElement, MouseMoveEvent, ScrollEvent, Styled,
    Subscription, Window, WindowId, canvas,
};

use crate::cards::preview::gates;
use rules::{Course, Presence, Spot};

pub struct Front {
    presence: Presence,
    course: Course,
    passing: bool,
    born: Instant,
    /// Un banc vit derrière : c'est lui qui dit s'il est devant (`pretend`).
    rehearsing: bool,
    watched: Option<(WindowId, Subscription)>,
    /// Un clic sous la souris tomberait-il sur cette app ? Sans sonde : oui.
    probe: Option<fn() -> bool>,
}

struct Handle(Entity<Front>);
impl Global for Handle {}

/// L'état de l'app (créé au premier usage). On l'OBSERVE pour s'arrêter : il prévient quand il change.
pub fn front(cx: &mut App) -> Entity<Front> {
    if let Some(handle) = cx.try_global::<Handle>() {
        return handle.0.clone();
    }
    let entity = cx.new(|_| Front {
        presence: Presence::Here,
        course: Course::default(),
        passing: false,
        born: Instant::now(),
        rehearsing: false,
        watched: None,
        probe: None,
    });
    cx.set_global(Handle(entity.clone()));
    entity
}

impl Front {
    /// Devant, et la main a bougé depuis le retour : ce qui joue peut continuer.
    pub fn present(&self) -> bool {
        self.presence.here()
    }

    /// Le pointeur ne fait que passer : rien ne commence sous lui.
    pub fn passing(&self) -> bool {
        self.passing
    }

    fn activated(&mut self, active: bool, cx: &mut Context<Self>) {
        let next = self.presence.activated(active);
        if next != self.presence {
            self.presence = next;
            self.course.forget();
            self.passing = false;
            cx.notify();
        }
    }

    fn moved(&mut self, at: Spot, view: Spot, cx: &mut Context<Self>) {
        self.course.moved(at, self.born.elapsed());
        let (was, passed) = (self.present(), self.passing);
        self.presence = self.presence.moved(at);
        self.passing = self.course.passes(view);
        if (was, passed) != (self.present(), self.passing) {
            cx.notify();
        }
    }
}

/// Une bande-annonce lancée par un survol peut-elle commencer, ou continuer ?
pub fn present(cx: &App) -> bool {
    cx.try_global::<Handle>()
        .is_none_or(|handle| handle.0.read(cx).present())
}

/// La souris est-elle vraiment sur NOTRE fenêtre ? À demander au moment de chercher ou de montrer une
/// bande-annonce, jamais à chaque mouvement : la question va au système.
pub fn pointer_is_ours(cx: &App) -> bool {
    let probe = cx.try_global::<Handle>().and_then(|handle| handle.0.read(cx).probe);
    probe.is_none_or(|probe| probe())
}

pub fn set_probe(probe: fn() -> bool, cx: &mut App) {
    front(cx).update(cx, |front, _| front.probe = Some(probe));
}

/// Suit l'activation de cette fenêtre (une fois par fenêtre : appelé à chaque dessin de sa racine).
pub fn watch(window: &mut Window, cx: &mut App) {
    let (front, id) = (front(cx), window.window_handle().window_id());
    if front.read(cx).rehearsing || front.read(cx).watched.as_ref().is_some_and(|(known, _)| *known == id) {
        return;
    }
    front.update(cx, |front, cx| {
        let active = cx.observe_window_activation(window, |front, window, cx| {
            front.activated(window.is_window_active(), cx);
        });
        front.watched = Some((id, active));
    });
}

/// Suit la souris de la fenêtre, où qu'elle y soit.
pub fn pointer_watch() -> impl IntoElement {
    canvas(
        |_, _, _| (),
        |_, (), window: &mut Window, _| {
            window.on_mouse_event(|event: &MouseMoveEvent, phase, window, cx| {
                if phase != DispatchPhase::Capture {
                    return;
                }
                let flat = |x: gpui::Pixels, y: gpui::Pixels| (f32::from(x), f32::from(y));
                let (at, view) = (event.position, window.viewport_size());
                gates::gates(cx).update(cx, |gates, cx| gates.hand(at, cx));
                front(cx).update(cx, |front, cx| {
                    front.moved(flat(at.x, at.y), flat(view.width, view.height), cx);
                });
            });
            // La page défile, où que soit la souris : rien ne s'ouvre ni ne s'allume sous elle.
            window.on_mouse_event(|event: &ScrollEvent, phase, _, cx| {
                if phase == DispatchPhase::Capture {
                    gates::gates(cx).update(cx, |gates, cx| gates.wheel(event.position, cx));
                }
            });
        },
    )
    .absolute()
    .size_0()
}

/// Un BANC vit en arrière-plan : sa fenêtre n'est jamais active. Il dit lui-même quand l'app passe derrière.
pub fn rehearse(cx: &mut App) {
    front(cx).update(cx, |front, _| front.rehearsing = true);
}

/// Ce que dirait le système (canal de banc, `front`) : le même chemin que la vraie activation.
pub fn pretend(active: bool, cx: &mut App) {
    front(cx).update(cx, |front, cx| front.activated(active, cx));
}

#[cfg(test)]
mod tests;
