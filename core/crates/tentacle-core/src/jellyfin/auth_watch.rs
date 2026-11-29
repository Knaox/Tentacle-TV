//! Le GUET DES 401 — portage de la fin de `fetchWithRetry.ts`.
//!
//! Un 401 isolé ne déconnecte personne (Jellyfin qui renouvelle ses jetons,
//! serveur qui redémarre). Au DEUXIÈME d'affilée, le guet demande un verdict
//! à la session — c'est elle qui tranche, en interrogeant le serveur, jamais
//! ce compteur. Toute réponse acceptée le remet à zéro.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// Le nombre de 401 CONSÉCUTIFS avant de demander un verdict. Il ne protège
/// de rien, il retarde seulement la question (à 5, une session morte
/// alternait 401 et réponses du cache sans jamais l'atteindre).
const AUTH_EXPIRE_THRESHOLD: u32 = 2;

type Verdict = Rc<dyn Fn()>;

#[derive(Default)]
struct State {
    consecutive: Cell<u32>,
    asking: Cell<bool>,
    logging_in: Cell<bool>,
    ask: RefCell<Option<Verdict>>,
}

/// Partagé par tous les clients d'une même session.
#[derive(Clone, Default)]
pub struct AuthWatch(Rc<State>);

impl AuthWatch {
    /// Ce qu'on appelle au seuil : la session y lance sa vérification, et
    /// rappelle `settled` quand elle a tranché.
    pub fn on_expired(&self, ask: impl Fn() + 'static) {
        *self.0.ask.borrow_mut() = Some(Rc::new(ask));
    }

    /// Une connexion est en cours : ses 401 (mauvais mot de passe) ne
    /// comptent pas.
    pub fn set_logging_in(&self, logging_in: bool) {
        self.0.logging_in.set(logging_in);
    }

    /// Un 401 sur une requête qui portait un jeton.
    pub fn unauthorized(&self) {
        if self.0.logging_in.get() {
            return;
        }
        self.0.consecutive.set(self.0.consecutive.get() + 1);
        if self.0.consecutive.get() >= AUTH_EXPIRE_THRESHOLD && !self.0.asking.get() {
            self.0.consecutive.set(0);
            self.0.asking.set(true);
            let ask = self.0.ask.borrow().clone();
            match ask {
                Some(ask) => ask(),
                None => self.0.asking.set(false),
            }
        }
    }

    /// Une réponse acceptée : le compteur repart de zéro.
    pub fn accepted(&self) {
        self.0.consecutive.set(0);
    }

    /// La session a tranché : le guet peut redemander (`resetAuthState`).
    pub fn settled(&self) {
        self.0.consecutive.set(0);
        self.0.asking.set(false);
    }

    /// Vrai pendant que la session vérifie.
    pub fn is_asking(&self) -> bool {
        self.0.asking.get()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_second_refusal_in_a_row_asks_once_until_settled() {
        let watch = AuthWatch::default();
        let asked = Rc::new(Cell::new(0));
        let counter = asked.clone();
        watch.on_expired(move || counter.set(counter.get() + 1));

        watch.unauthorized();
        assert_eq!(asked.get(), 0, "un 401 isolé ne demande rien");
        watch.accepted();
        watch.unauthorized();
        assert_eq!(asked.get(), 0, "une réponse acceptée remet à zéro");
        watch.unauthorized();
        assert_eq!(asked.get(), 1);
        for _ in 0..6 {
            watch.unauthorized();
        }
        assert_eq!(asked.get(), 1, "pas de seconde question tant que la première court");
        watch.settled();
        watch.unauthorized();
        watch.unauthorized();
        assert_eq!(asked.get(), 2);
    }

    #[test]
    fn a_login_in_progress_never_counts() {
        let watch = AuthWatch::default();
        let asked = Rc::new(Cell::new(false));
        let flag = asked.clone();
        watch.on_expired(move || flag.set(true));
        watch.set_logging_in(true);
        for _ in 0..5 {
            watch.unauthorized();
        }
        assert!(!asked.get());
    }
}
