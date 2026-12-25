//! Le carnet du fil, contre un faux service qui rend, reprend et retient comme `power-profiles-daemon` et `tuned-ppd`.
use super::*;

const PLUGGED: Ask = Ask::Auto { on_battery: false };
const AWAY: Ask = Ask::Auto { on_battery: true };

/// Le PC : son profil à lui, et le nôtre par-dessus.
struct Pc {
    ledger: Ledger,
    own: &'static str,
    held: Option<u32>,
    cookies: u32,
    on_battery: bool,
}

fn pc(own: &'static str) -> Pc {
    Pc {
        ledger: Ledger::default(),
        own,
        held: None,
        cookies: 0,
        on_battery: false,
    }
}

impl Pc {
    fn seen(&self) -> Seen {
        Seen {
            active: self.held.map_or(self.own, |_| "performance").into(),
            borrowed: false,
        }
    }

    /// Un mot de l'app ; rend : le profil est-il tenu ?
    fn says(&mut self, ask: Ask) -> bool {
        if let Ask::Auto { on_battery } = ask {
            self.on_battery = on_battery;
        }
        let seen = self.seen();
        match self.ledger.step(ask, &seen) {
            Step::Nothing => {}
            Step::Hold => {
                self.cookies += 1;
                self.held = Some(self.cookies);
                self.ledger.held(self.cookies, seen);
            }
            Step::Release(cookie) => {
                assert_eq!(self.held.take(), Some(cookie));
                self.ledger.released();
                // Le service l'annonce aussi quand c'est nous.
                assert!(!self.ledger.taken_back(cookie, self.on_battery));
            }
        }
        self.held.is_some()
    }

    /// Un profil choisi ailleurs : les prises tombent. Rend : le carnet y a-t-il vu une main ?
    fn picks(&mut self, profile: &'static str) -> bool {
        self.own = profile;
        let taken = self.held.take();
        taken.is_some_and(|cookie| self.ledger.taken_back(cookie, self.on_battery))
    }
}

#[test]
fn a_plugged_pc_in_power_saver_is_held_at_every_return() {
    // Le PC de Damien.
    let mut pc = pc("power-saver");
    assert!(pc.says(PLUGGED));
    for _ in 0..3 {
        assert!(!pc.says(Ask::Rest));
        assert!(pc.says(PLUGGED));
    }
}

#[test]
fn power_saver_on_battery_is_respected() {
    let mut pc = pc("power-saver");
    assert!(!pc.says(AWAY));
    // Branché, puis débranché : tenu, puis rendu à l'économie que nous recouvrions.
    assert!(pc.says(PLUGGED));
    assert!(!pc.says(AWAY));
    assert!(pc.says(PLUGGED));
}

#[test]
fn a_low_battery_saver_is_not_a_hand() {
    // KDE pose l'économie d'énergie quand la batterie baisse ; branché de nouveau, l'automatique reprend.
    let mut pc = pc("balanced");
    assert!(pc.says(AWAY));
    assert!(!pc.says(Ask::Rest));
    pc.picks("power-saver");
    assert!(!pc.says(AWAY));
    assert!(pc.says(PLUGGED));
}

#[test]
fn another_profile_on_battery_is_held() {
    let mut pc = pc("balanced");
    assert!(pc.says(AWAY));
    assert!(pc.says(PLUGGED) && pc.says(AWAY), "le câble ne le fait pas battre");
}

#[test]
fn a_profile_picked_while_we_hold_wins_until_the_setting_changes() {
    let mut pc = pc("power-saver");
    assert!(pc.says(PLUGGED));
    assert!(pc.picks("balanced"));
    assert!(!pc.says(PLUGGED), "au même endroit");
    assert!(!pc.says(Ask::Rest));
    assert!(!pc.says(PLUGGED), "ni à la prochaine activation");
    assert!(!pc.says(AWAY) && !pc.says(PLUGGED), "ni au gré du câble");
    pc.ledger.forget();
    assert!(pc.says(PLUGGED));
}

#[test]
fn a_profile_picked_while_we_are_away_wins_too() {
    // Le menu de KDE prend la main à la fenêtre : quatre secondes plus tard le profil est rendu, et la main choisit après.
    let mut pc = pc("power-saver");
    assert!(pc.says(PLUGGED));
    assert!(!pc.says(Ask::Rest));
    assert!(!pc.picks("balanced"), "rien n'était tenu");
    assert!(!pc.says(PLUGGED));
    assert!(!pc.says(PLUGGED));
    pc.ledger.forget();
    assert!(pc.says(PLUGGED));
}

#[test]
fn a_desktop_that_follows_the_cable_is_not_a_hand() {
    let mut pc = pc("balanced");
    assert!(pc.says(PLUGGED));
    // Débranché : KDE pose l'économie d'énergie avant que l'app ait redit son mot.
    pc.on_battery = true;
    assert!(!pc.picks("power-saver"));
    assert!(!pc.says(AWAY), "respectée");
    pc.picks("balanced");
    assert!(pc.says(PLUGGED), "rebranché, tenu de nouveau");
    // Le même câble, l'app étant ailleurs.
    assert!(!pc.says(Ask::Rest));
    pc.picks("power-saver");
    assert!(!pc.says(AWAY));
    pc.picks("balanced");
    assert!(pc.says(PLUGGED));
}

#[test]
fn always_takes_it_back_at_the_next_return() {
    let mut pc = pc("balanced");
    assert!(pc.says(Ask::Always));
    pc.picks("power-saver");
    assert!(!pc.says(Ask::Rest));
    assert!(pc.says(Ask::Always));
}

#[test]
fn another_app_s_hold_is_not_a_choice() {
    let mut ledger = Ledger::default();
    let seen = |active: &str, borrowed| Seen {
        active: active.into(),
        borrowed,
    };
    assert_eq!(ledger.step(PLUGGED, &seen("balanced", false)), Step::Hold);
    ledger.held(7, seen("balanced", false));
    assert_eq!(ledger.step(Ask::Rest, &Seen::default()), Step::Release(7));
    ledger.released();
    // Un jeu tient « performance » au retour ; nous aussi, puis il s'en va et nous aussi.
    assert_eq!(ledger.step(PLUGGED, &seen("performance", true)), Step::Hold);
    ledger.held(8, seen("performance", true));
    assert_eq!(ledger.step(Ask::Rest, &Seen::default()), Step::Release(8));
    ledger.released();
    assert_eq!(ledger.step(PLUGGED, &seen("balanced", false)), Step::Hold);
}

#[test]
fn a_profile_the_service_cannot_give_back_is_never_covered() {
    // Un profil TuneD posé à la main : `tuned-ppd` le dit « unknown ». Muet : rien ne prouve ce qu'il rendrait.
    for own in ["unknown", ""] {
        let mut pc = pc(own);
        assert!(!pc.says(PLUGGED) && !pc.says(AWAY));
        pc.own = "balanced";
        assert!(pc.says(PLUGGED), "un profil connu revenu, l'automatique reprend");
    }
    assert!(pc("unknown").says(Ask::Always), "« Toujours » est un choix explicite");
}

#[test]
fn a_service_that_does_not_answer_proves_no_hand() {
    let mut pc = pc("balanced");
    assert!(pc.says(PLUGGED));
    assert!(!pc.says(Ask::Rest));
    pc.own = "";
    assert!(!pc.says(PLUGGED));
    pc.own = "balanced";
    assert!(pc.says(PLUGGED));
}

#[test]
fn the_service_is_read_only_when_it_decides() {
    let mut pc = pc("balanced");
    assert!(pc.ledger.needs_a_look(PLUGGED) && pc.ledger.needs_a_look(Ask::Always));
    assert!(!pc.ledger.needs_a_look(Ask::Rest));
    pc.says(PLUGGED);
    assert!(!pc.ledger.needs_a_look(PLUGGED), "déjà tenu");
    pc.picks("power-saver");
    assert!(!pc.ledger.needs_a_look(PLUGGED), "une main l'a repris");
    assert!(pc.ledger.needs_a_look(Ask::Always));
}
