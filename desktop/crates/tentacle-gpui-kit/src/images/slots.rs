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
use std::future::Future;
use std::pin::Pin;
use std::sync::Mutex;
use std::task::{Context, Poll, Waker};

pub(super) struct Slots {
    total: usize,
    near_cap: usize,
    state: Mutex<State>,
}

struct State {
    free: usize,
    visible_busy: usize,
    near_busy: usize,
    /// Images à l'écran qui attendent une place : tant qu'il y en a, l'approche n'en prend pas.
    visible_waiting: usize,
    wakers: Vec<Waker>,
}

impl State {
    fn may_take(&self, visible: bool, slots: &Slots) -> bool {
        if self.free == 0 {
            return false;
        }
        let near_cap = if self.visible_busy == 0 {
            slots.total.saturating_sub(1).max(1)
        } else {
            slots.near_cap
        };
        visible || (self.visible_waiting == 0 && self.near_busy < near_cap)
    }
}

impl Slots {
    pub(super) fn new(total: usize, near_cap: usize) -> Self {
        Self {
            total,
            near_cap,
            state: Mutex::new(State {
                free: total,
                visible_busy: 0,
                near_busy: 0,
                visible_waiting: 0,
                wakers: Vec::new(),
            }),
        }
    }

    /// Une place : `near` pour une image seulement à l'approche de l'écran.
    pub(super) fn acquire(&self, near: bool) -> Acquire<'_> {
        Acquire {
            slots: self,
            visible: !near,
            waiting: false,
            taken: false,
        }
    }

    fn release(&self, visible: bool) {
        let wakers = {
            let mut state = self.state.lock().unwrap();
            state.free += 1;
            if visible {
                state.visible_busy -= 1;
            } else {
                state.near_busy -= 1;
            }
            std::mem::take(&mut state.wakers)
        };
        // Tous réveillés : chacun revérifie sa règle (une image à l'écran qui attend passe d'abord).
        for waker in wakers {
            waker.wake();
        }
    }
}

pub(super) struct Acquire<'a> {
    slots: &'a Slots,
    visible: bool,
    /// Compté dans `visible_waiting` (image à l'écran seulement).
    waiting: bool,
    taken: bool,
}

impl<'a> Future for Acquire<'a> {
    type Output = Slot<'a>;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Slot<'a>> {
        let slots = self.slots;
        let mut state = slots.state.lock().unwrap();
        if self.waiting {
            // Sa propre attente ne la retient pas.
            state.visible_waiting -= 1;
            self.waiting = false;
        }
        if state.may_take(self.visible, slots) {
            state.free -= 1;
            if self.visible {
                state.visible_busy += 1;
            } else {
                state.near_busy += 1;
            }
            drop(state);
            self.taken = true;
            return Poll::Ready(Slot {
                slots,
                visible: self.visible,
            });
        }
        if self.visible {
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
        if self.waiting && !self.taken {
            let wakers = {
                let mut state = self.slots.state.lock().unwrap();
                state.visible_waiting -= 1;
                std::mem::take(&mut state.wakers)
            };
            for waker in wakers {
                waker.wake();
            }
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
