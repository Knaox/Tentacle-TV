//! Ce que le fil du bus RETIENT entre deux mots de l'app : le profil qu'il tient, celui du PC avant lui, et si
//! quelqu'un en a choisi un autre — sans bus.
use super::rule::Ask;

const SAVER: &str = "power-saver";
/// Les profils que le service sait RENDRE. `tuned-ppd` en dit un autre (« unknown ») quand l'utilisateur a posé un profil
/// TuneD à lui : une prise le remplacerait pour de bon, le service reviendrait au dernier de ceux-ci.
const RETURNABLE: [&str; 3] = [SAVER, "balanced", "performance"];

/// Le service, lu quand rien n'est tenu par nous.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Seen {
    pub active: String,
    /// Une autre app tient un profil : celui qu'on lit n'est pas le choix de l'utilisateur.
    pub borrowed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Step {
    Nothing,
    Hold,
    Release(u32),
}

/// Le profil du PC avant le nôtre.
#[derive(Clone, Debug)]
struct Before {
    profile: String,
    on_battery: bool,
}

#[derive(Debug, Default)]
pub(super) struct Ledger {
    cookie: Option<u32>,
    before: Option<Before>,
    /// La source au dernier mot de l'app.
    on_battery: bool,
    /// Un profil choisi à la main l'emporte : l'automatique ne reprend plus rien, jusqu'au prochain lancement ou à un
    /// changement du réglage (`forget`).
    given_up: bool,
}

impl Ledger {
    /// Le service n'est à lire que pour ce mot-là.
    pub(super) fn needs_a_look(&self, ask: Ask) -> bool {
        self.cookie.is_none() && !self.given_up_on(ask) && ask != Ask::Rest
    }

    fn given_up_on(&self, ask: Ask) -> bool {
        self.given_up && matches!(ask, Ask::Auto { .. })
    }

    /// PUR : que faire de ce mot de l'app ? `seen` : le service, quand `needs_a_look`.
    pub(super) fn step(&mut self, ask: Ask, seen: &Seen) -> Step {
        if let Ask::Auto { on_battery } = ask {
            self.on_battery = on_battery;
        }
        match (self.cookie, ask) {
            (Some(cookie), Ask::Rest) => Step::Release(cookie),
            // Débranché : l'économie d'énergie que nous recouvrions vaut de nouveau.
            (Some(cookie), Ask::Auto { on_battery: true }) if self.covers_the_saver() => Step::Release(cookie),
            (Some(_), _) | (None, Ask::Rest) => Step::Nothing,
            (None, Ask::Always) => Step::Hold,
            (None, Ask::Auto { on_battery: true }) if seen.active == SAVER => Step::Nothing,
            (None, Ask::Auto { .. }) if !RETURNABLE.contains(&seen.active.as_str()) => Step::Nothing,
            (None, Ask::Auto { .. }) => {
                self.given_up |= self.changed_by_hand(seen);
                if self.given_up { Step::Nothing } else { Step::Hold }
            }
        }
    }

    fn covers_the_saver(&self) -> bool {
        self.before.as_ref().is_some_and(|before| before.profile == SAVER)
    }

    /// Le profil du PC n'est plus celui que nous avions rendu : quelqu'un l'a choisi pendant qu'on était ailleurs. La
    /// source ayant changé aussi, c'est le bureau qui suit le câble (KDE sait le faire), pas une main.
    fn changed_by_hand(&self, seen: &Seen) -> bool {
        let same_source = |before: &&Before| before.on_battery == self.on_battery;
        let before = self.before.as_ref().filter(same_source);
        !seen.borrowed && before.is_some_and(|before| before.profile != seen.active)
    }

    /// Le service a accepté.
    pub(super) fn held(&mut self, cookie: u32, seen: Seen) {
        self.cookie = Some(cookie);
        self.before = (!seen.borrowed).then_some(Before {
            profile: seen.active,
            on_battery: self.on_battery,
        });
    }

    /// Nous l'avons rendu. Le service l'annonce aussi (`ProfileReleased`), et `taken_back` n'y verra pas une main.
    pub(super) fn released(&mut self) {
        self.cookie = None;
        if let Some(before) = &mut self.before {
            before.on_battery = self.on_battery;
        }
    }

    /// Le service annonce un profil rendu. Rend `true` si une main l'a repris au nôtre. `on_battery` : la source à cet
    /// instant — changée depuis le dernier mot de l'app, c'est le bureau qui suit le câble.
    pub(super) fn taken_back(&mut self, cookie: u32, on_battery: bool) -> bool {
        if self.cookie != Some(cookie) {
            return false;
        }
        self.cookie = None;
        self.before = None;
        let by_hand = on_battery == self.on_battery;
        self.given_up |= by_hand;
        by_hand
    }

    /// Le réglage vient de changer : ce qui a été choisi à la main avant lui ne compte plus.
    pub(super) fn forget(&mut self) {
        self.given_up = false;
        self.before = self.before.take().filter(|_| self.cookie.is_some());
    }
}

#[cfg(test)]
#[path = "ledger_tests.rs"]
mod tests;
