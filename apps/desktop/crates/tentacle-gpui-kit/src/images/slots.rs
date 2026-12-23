//! Les CONNEXIONS des images, par priorité (D-32) — le rôle du `ResourceScheduler` de Chromium,
//! qui fait passer les images de la fenêtre avant celles d'en dessous sans laisser une connexion
//! inoccupée :
//!
//! - une image À L'ÉCRAN prend toute place libre, et une place rendue va d'abord à elle ;
//! - une image seulement À L'APPROCHE ne prend une place que si aucune image à l'écran n'attend,
//!   et n'en tient que `near_cap` tant qu'une image à l'écran est en vol ; plus rien à l'écran :
//!   toutes les places SAUF UNE — celle qu'une image à l'écran demandée ensuite (une bannière dont
//!   les données arrivent, un défilement) trouve libre, sans attendre qu'une affiche d'en dessous
//!   finisse.
//!
//! Mesuré au banc (Films, en direct à 60 ms d'aller-retour) : deux places pour l'approche, même
//! quand plus rien d'autre n'attendait, faisaient passer douze affiches sous le pli en six
//! allers-retours, quatre connexions sur six inoccupées.
//!
//! L'écran bouge pendant qu'une image attend (24/12) : son BILLET (`Ticket`) dit à chaque image dessinée si on
//! la voit. Arrivée à l'écran, elle passe devant ; partie loin, son attente est abandonnée — un grand
//! défilement ne laisse pas une file d'affiches que plus personne ne regarde.
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};

/// Ce que la boîte dit de son image pendant qu'elle attend.
#[derive(Debug, Default)]
pub(super) struct Ticket {
    /// À l'écran (et pas seulement à l'approche).
    visible: AtomicBool,
    /// Sa place est prise : la demande est partie, elle ira au bout.
    started: AtomicBool,
}

impl Ticket {
    pub(super) fn new(visible: bool) -> Arc<Self> {
        Arc::new(Self {
            visible: AtomicBool::new(visible),
            started: AtomicBool::new(false),
        })
    }

    /// À l'écran ou non, à cette image ; vrai si une attente change de rang.
    pub(super) fn see(&self, visible: bool) -> bool {
        self.visible.swap(visible, Ordering::Relaxed) != visible && !self.started()
    }

    pub(super) fn visible(&self) -> bool {
        self.visible.load(Ordering::Relaxed)
    }

    pub(super) fn started(&self) -> bool {
        self.started.load(Ordering::Relaxed)
    }
}

pub(super) struct Slots {
    state: Mutex<State>,
}

struct State {
    total: usize,
    near_cap: usize,
    visible_busy: usize,
    near_busy: usize,
    /// Images à l'écran qui attendent une place : tant qu'il y en a, l'approche n'en prend pas.
    visible_waiting: usize,
    wakers: Vec<Waker>,
}

impl State {
    fn may_take(&self, visible: bool) -> bool {
        if self.visible_busy + self.near_busy >= self.total {
            return false;
        }
        let near_cap = if self.visible_busy == 0 {
            self.total.saturating_sub(1).max(1)
        } else {
            self.near_cap
        };
        visible || (self.visible_waiting == 0 && self.near_busy < near_cap)
    }
}

impl Slots {
    pub(super) fn new(total: usize, near_cap: usize) -> Self {
        Self {
            state: Mutex::new(State {
                total,
                near_cap,
                visible_busy: 0,
                near_busy: 0,
                visible_waiting: 0,
                wakers: Vec::new(),
            }),
        }
    }

    /// Combien de places : le serveur vient de dire s'il répond en HTTP/2 — ses réponses se partagent alors
    /// UNE connexion, et la borne des connexions de HTTP/1.1 n'a plus d'objet (six à la fois, une page de
    /// vingt affiches faisait quatre allers-retours). L'écran d'abord, comme avant.
    pub(super) fn set_places(&self, total: usize, near_cap: usize) {
        let mut state = self.state.lock().unwrap();
        if state.total != total {
            (state.total, state.near_cap) = (total, near_cap);
            drop(state);
            self.nudge();
        }
    }

    /// Une attente a changé de rang, ou s'en est allée : chacune revérifie sa règle.
    pub(super) fn nudge(&self) {
        let wakers = std::mem::take(&mut self.state.lock().unwrap().wakers);
        for waker in wakers {
            waker.wake();
        }
    }

    /// Une place pour l'image de ce billet.
    pub(super) fn acquire(&self, ticket: &Arc<Ticket>) -> Acquire<'_> {
        Acquire {
            slots: self,
            ticket: ticket.clone(),
            waiting: false,
        }
    }

    fn release(&self, visible: bool) {
        {
            let mut state = self.state.lock().unwrap();
            if visible {
                state.visible_busy -= 1;
            } else {
                state.near_busy -= 1;
            }
        }
        // Tous réveillés : une image à l'écran qui attend passe d'abord.
        self.nudge();
    }
}

pub(super) struct Acquire<'a> {
    slots: &'a Slots,
    ticket: Arc<Ticket>,
    /// Comptée dans `visible_waiting` (image à l'écran seulement).
    waiting: bool,
}

impl<'a> Future for Acquire<'a> {
    type Output = Slot<'a>;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Slot<'a>> {
        let (slots, visible) = (self.slots, self.ticket.visible());
        let mut state = slots.state.lock().unwrap();
        if self.waiting {
            // Sa propre attente ne la retient pas.
            state.visible_waiting -= 1;
            self.waiting = false;
        }
        if state.may_take(visible) {
            if visible {
                state.visible_busy += 1;
            } else {
                state.near_busy += 1;
            }
            drop(state);
            self.ticket.started.store(true, Ordering::Relaxed);
            return Poll::Ready(Slot { slots, visible });
        }
        if visible {
            state.visible_waiting += 1;
            self.waiting = true;
        }
        state.wakers.push(cx.waker().clone());
        Poll::Pending
    }
}

impl Drop for Acquire<'_> {
    fn drop(&mut self) {
        // Abandonnée en attendant (l'image n'est plus voulue) : elle ne retient plus l'approche.
        if self.waiting {
            self.slots.state.lock().unwrap().visible_waiting -= 1;
            self.slots.nudge();
        }
    }
}

/// Une place tenue ; rendue en tombant.
pub(super) struct Slot<'a> {
    slots: &'a Slots,
    visible: bool,
}

impl Drop for Slot<'_> {
    fn drop(&mut self) {
        self.slots.release(self.visible);
    }
}

#[cfg(test)]
#[path = "slots_tests.rs"]
mod tests;
