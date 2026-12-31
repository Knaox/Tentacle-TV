//! POSER UN CODE PIN, d'un pavé de téléphone : l'actuel s'il est exigé, le nouveau, puis encore une fois. Le moteur tient ce qui
//! se tape le temps de l'envoyer, une fois ; rien ne s'en garde. L'app dit la touche, et dessine.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::FamilyEvent;
use super::gestures::{FamilyGestureIntent, handle_gesture};
use super::limits::FAMILY_PIN_LENGTH;
use crate::context::CoreContext;
use crate::door::Event;
use crate::freshness::{Subject, stale};
use crate::text::said::Said;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum PinSetupStep {
    Current,
    #[default]
    Next,
    Again,
}

/// Une touche du pavé, ou le bouton dessous.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export)]
pub enum PinSetupKey {
    Digit {
        digit: String,
    },
    Erase,
    Back,
    /// Retirer le code.
    Remove,
}

/// Ce que montre le pavé.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PinSetupView {
    pub label: Said,
    /// Les points pleins.
    pub count: usize,
    /// Change à chaque refus : les points tremblent.
    pub refusals: u32,
    pub removing: bool,
    /// Le code est parti : le pavé ne prend plus rien.
    pub sending: bool,
    /// Deux saisies différentes : on reprend au nouveau.
    pub mismatch: bool,
}

/// Ce qu'une touche a donné.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PinSetupMove {
    pub view: PinSetupView,
    /// La flèche, au premier pas : on s'en va.
    pub leave: bool,
    /// C'est fait : à dire, et la page se ferme.
    pub done: Option<Said>,
    /// Le code du refus (`familyRefusalText`).
    pub refused: Option<String>,
}

#[derive(Clone, Default)]
struct Setup {
    /// Chaque ouverture a son numéro : la réponse d'une page quittée s'écarte.
    turn: u64,
    step: PinSetupStep,
    digits: String,
    current: Option<String>,
    next: Option<String>,
    removing: bool,
    sending: bool,
    mismatch: bool,
    refusals: u32,
    needs_current: bool,
    /// Le code d'un invité ; absent, le sien.
    guest: Option<String>,
}

/// Ce qui part, une fois tout saisi.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Order {
    current: Option<String>,
    next: Option<String>,
}

impl Setup {
    fn restart(&mut self, removing: bool) {
        self.step = if self.needs_current {
            PinSetupStep::Current
        } else {
            PinSetupStep::Next
        };
        self.digits.clear();
        self.current = None;
        self.next = None;
        self.removing = removing;
        self.sending = false;
    }

    /// Un chiffre de plus ; au quatrième, l'étape suivante, ou l'envoi.
    fn digit(&mut self, digit: &str) -> Option<Order> {
        self.mismatch = false;
        if self.sending || !matches!(digit.as_bytes(), [b'0'..=b'9']) {
            return None;
        }
        self.digits.push_str(digit);
        if self.digits.len() < FAMILY_PIN_LENGTH {
            return None;
        }
        let typed = std::mem::take(&mut self.digits);
        let order = match self.step {
            PinSetupStep::Current if self.removing => Order {
                current: Some(typed.clone()),
                next: None,
            },
            PinSetupStep::Current => {
                self.current = Some(typed);
                self.step = PinSetupStep::Next;
                return None;
            }
            PinSetupStep::Next => {
                self.next = Some(typed);
                self.step = PinSetupStep::Again;
                return None;
            }
            PinSetupStep::Again if self.next.as_ref() != Some(&typed) => {
                self.next = None;
                self.step = PinSetupStep::Next;
                self.mismatch = true;
                self.refusals += 1;
                return None;
            }
            PinSetupStep::Again => Order {
                current: self.current.clone(),
                next: Some(typed.clone()),
            },
        };
        // Les quatre points restent pleins le temps de la réponse.
        self.digits = typed;
        Some(order)
    }

    /// La flèche ; vrai : au premier pas, on s'en va.
    fn back(&mut self) -> bool {
        let first = if self.needs_current {
            PinSetupStep::Current
        } else {
            PinSetupStep::Next
        };
        self.mismatch = false;
        if !self.removing && self.step == first {
            return true;
        }
        self.restart(false);
        false
    }

    fn view(&self) -> PinSetupView {
        PinSetupView {
            label: Said::key(match self.step {
                PinSetupStep::Current => "family:pin.currentLabel",
                PinSetupStep::Next => "familyWeb:pin.label",
                PinSetupStep::Again => "familyWeb:pin.confirmLabel",
            }),
            count: self.digits.len(),
            refusals: self.refusals,
            removing: self.removing,
            sending: self.sending,
            mismatch: self.mismatch,
        }
    }

    fn still(&self) -> PinSetupMove {
        PinSetupMove {
            view: self.view(),
            leave: false,
            done: None,
            refused: None,
        }
    }
}

/// `has_pin` : il y en a déjà un. Un code d'invité se remplace sans l'ancien : c'est son gérant qui le pose.
pub fn open(context: &CoreContext, has_pin: bool, guest: Option<String>) -> PinSetupView {
    context.with_state(|setup: &mut Setup| {
        *setup = Setup {
            turn: setup.turn + 1,
            needs_current: has_pin && guest.is_none(),
            guest,
            ..Setup::default()
        };
        setup.restart(false);
        setup.view()
    })
}

/// La page se ferme : rien de ce qui se tapait ne reste.
pub fn close(context: &CoreContext) {
    context.with_state(|setup: &mut Setup| {
        *setup = Setup {
            turn: setup.turn + 1,
            ..Setup::default()
        }
    });
}

async fn send(context: &CoreContext, order: Order) -> PinSetupMove {
    let (turn, guest, view) = context.with_state(|setup: &mut Setup| {
        setup.sending = true;
        (setup.turn, setup.guest.clone(), setup.view())
    });
    context.events.emit(&Event::Family(FamilyEvent::PinSetup { view }));
    let done = Said::key(if order.next.is_some() {
        "familyWeb:pin.saved"
    } else {
        "familyWeb:pin.removed"
    });
    let gesture = match guest {
        Some(user_id) => FamilyGestureIntent::FamilySetGuestPin {
            user_id,
            next: order.next,
        },
        None => FamilyGestureIntent::FamilySetOwnPin {
            next: order.next,
            current: order.current,
        },
    };
    // Le pavé est lui-même un geste : en boîte, l'aller-retour a une taille.
    let answer = Box::pin(handle_gesture(context, gesture)).await;
    if answer.is_ok() {
        stale::say_changed(context, &[Subject::Family]);
    }
    context.with_state(|setup: &mut Setup| {
        if setup.turn == turn {
            setup.refusals += u32::from(answer.is_err());
            setup.restart(false);
        }
        PinSetupMove {
            done: answer.is_ok().then_some(done),
            refused: answer.err().map(|refusal| refusal.0.to_owned()),
            ..setup.still()
        }
    })
}

pub async fn press(context: &CoreContext, key: PinSetupKey) -> PinSetupMove {
    let (still, order) = context.with_state(|setup: &mut Setup| {
        let mut leave = false;
        let mut order = None;
        match key {
            _ if setup.sending => {}
            PinSetupKey::Digit { digit } => order = setup.digit(&digit),
            PinSetupKey::Erase => {
                setup.digits.pop();
            }
            PinSetupKey::Back => leave = setup.back(),
            // Un code d'invité se retire sans rien taper.
            PinSetupKey::Remove if setup.guest.is_some() => {
                order = Some(Order {
                    current: None,
                    next: None,
                })
            }
            PinSetupKey::Remove => setup.restart(true),
        }
        (PinSetupMove { leave, ..setup.still() }, order)
    });
    match order {
        Some(order) => send(context, order).await,
        None => still,
    }
}

#[cfg(test)]
#[path = "pin_setup_tests.rs"]
mod tests;
