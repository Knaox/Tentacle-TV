//! Ce qui RETIENT les commandes du lecteur depuis l'extérieur du lecteur : le chat de Watch Together
//! (06/12, demande de Damien : « quand j'écris dans le chat ou interagis avec le chat watch together
//! on doit pas avoir l'overlay qui disparaît »).
//!
//! La bulle et le panneau du chat flottent sur la vidéo et arrêtent le survol (`Floats`) : le lecteur
//! ne voyait aucun geste fait dans le chat, masquait ses commandes 3 s après le dernier mouvement sur
//! l'image — et le chat, qui s'efface avec elles, disparaissait sous la main, saisie comprise.
//!
//! Désormais le chat DIT au lecteur, sans dépendre de lui :
//! - `report_controls_hold(vrai)` à chaque dessin tant que sa saisie a le focus ou que son sélecteur
//!   (emoji, GIF) est ouvert : les commandes restent ;
//! - `note_controls_activity()` à chaque geste (survol, clic, défilement, frappe) : le délai de masquage
//!   repart de là, comme d'un mouvement sur l'image. La retenue relâchée compte aussi pour un geste.
//!
//! Garde-fous (une retenue oubliée laisserait les commandes sur l'anime pour toujours) :
//! - une retenue n'est crue que redite depuis moins de `HOLD_FRESH` (le chat se redessine à chaque
//!   image du lecteur ; un chat qui n'est plus dessiné — groupe quitté — cesse de retenir) ;
//! - ni au-delà de `HOLD_IDLE_LIMIT` sans aucun geste dans le chat (saisie restée focalisée pendant
//!   qu'on regarde) : le masquage reprend son cours ordinaire.
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Une retenue non redite depuis ce délai ne vaut plus.
pub const HOLD_FRESH: Duration = Duration::from_secs(5);
/// Une retenue sans aucun geste dans le chat depuis ce délai ne vaut plus.
pub const HOLD_IDLE_LIMIT: Duration = Duration::from_secs(60);
/// Le lecteur revient voir une retenue à ce rythme (sa fin relance le délai ordinaire).
pub const HOLD_POLL: Duration = Duration::from_millis(400);

/// Ce que le chat a dit, gardé entre deux décisions du lecteur.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HoldState {
    /// Le chat retient (saisie focalisée, sélecteur ouvert), à son dernier dessin.
    pub held: bool,
    /// Quand il l'a dit pour la dernière fois.
    pub reported_at: Option<Instant>,
    /// Son dernier geste (ou la fin de sa retenue).
    pub activity: Option<Instant>,
}

impl HoldState {
    /// Un dessin du chat : retient-il ? La retenue relâchée vaut un geste (le délai repart d'elle).
    pub fn report(&mut self, held: bool, now: Instant) {
        if self.held != held {
            self.activity = Some(now);
        }
        self.held = held;
        self.reported_at = Some(now);
    }

    pub fn note_activity(&mut self, now: Instant) {
        self.activity = Some(now);
    }

    /// La retenue vaut-elle encore (fraîche, et un geste récent) ?
    pub fn holds(&self, now: Instant) -> bool {
        let recent =
            |at: Option<Instant>, limit: Duration| at.is_some_and(|at| now.saturating_duration_since(at) < limit);
        self.held && recent(self.reported_at, HOLD_FRESH) && recent(self.activity, HOLD_IDLE_LIMIT)
    }
}

/// La règle du masquage : `None`, il est temps de masquer ; sinon, revenir voir dans ce délai.
/// `own_activity` : le dernier geste vu par le lecteur lui-même (pointeur sur l'image, touches).
pub fn hide_wait(state: &HoldState, now: Instant, own_activity: Instant, hide_after: Duration) -> Option<Duration> {
    if state.holds(now) {
        return Some(HOLD_POLL);
    }
    let last = state.activity.map_or(own_activity, |chat| chat.max(own_activity));
    let idle = now.saturating_duration_since(last);
    (idle < hide_after).then(|| hide_after - idle)
}

static STATE: Mutex<HoldState> = Mutex::new(HoldState {
    held: false,
    reported_at: None,
    activity: None,
});

fn with_state<T>(change: impl FnOnce(&mut HoldState) -> T) -> T {
    change(&mut STATE.lock().unwrap_or_else(|poisoned| poisoned.into_inner()))
}

/// Le chat, à chaque dessin : retient-il les commandes ?
pub fn report_controls_hold(held: bool) {
    with_state(|state| state.report(held, Instant::now()));
}

/// Un geste dans le chat (survol, clic, défilement, frappe).
pub fn note_controls_activity() {
    with_state(|state| state.note_activity(Instant::now()));
}

/// Le lecteur, avant de masquer ses commandes (`hide_wait` sur l'état gardé).
pub fn controls_hide_wait(own_activity: Instant, hide_after: Duration) -> Option<Duration> {
    let state = with_state(|state| *state);
    hide_wait(&state, Instant::now(), own_activity, hide_after)
}

#[cfg(test)]
mod tests {
    use super::*;

    const HIDE: Duration = Duration::from_secs(3);

    fn at(base: Instant, ms: u64) -> Instant {
        base + Duration::from_millis(ms)
    }

    #[test]
    fn sans_chat_le_delai_ordinaire_court_depuis_le_dernier_geste_du_lecteur() {
        let t0 = Instant::now();
        let state = HoldState::default();
        assert_eq!(hide_wait(&state, at(t0, 1_000), t0, HIDE), Some(Duration::from_secs(2)));
        assert_eq!(hide_wait(&state, at(t0, 3_000), t0, HIDE), None);
    }

    #[test]
    fn un_geste_dans_le_chat_repousse_le_masquage_de_trois_secondes() {
        let t0 = Instant::now();
        let mut state = HoldState::default();
        state.note_activity(at(t0, 2_500));
        assert_eq!(
            hide_wait(&state, at(t0, 3_000), t0, HIDE),
            Some(Duration::from_millis(2_500))
        );
        assert_eq!(hide_wait(&state, at(t0, 5_500), t0, HIDE), None);
    }

    #[test]
    fn la_saisie_focalisee_retient_les_commandes_puis_le_delai_repart_de_sa_fin() {
        let t0 = Instant::now();
        let mut state = HoldState::default();
        // Le chat retient pendant 20 s, redit à chaque image, avec une frappe toutes les 5 s.
        for ms in (0..20_000).step_by(500) {
            state.report(true, at(t0, ms));
            if ms % 5_000 == 0 {
                state.note_activity(at(t0, ms));
            }
            assert_eq!(hide_wait(&state, at(t0, ms), t0, HIDE), Some(HOLD_POLL), "à {ms} ms");
        }
        // Focus perdu à 20 s : trois secondes de plus, pas une de moins.
        state.report(false, at(t0, 20_000));
        assert_eq!(
            hide_wait(&state, at(t0, 22_000), t0, HIDE),
            Some(Duration::from_secs(1))
        );
        assert_eq!(hide_wait(&state, at(t0, 23_000), t0, HIDE), None);
    }

    #[test]
    fn une_retenue_plus_redite_ne_retient_plus() {
        let t0 = Instant::now();
        let mut state = HoldState::default();
        state.report(true, t0);
        // Le chat n'est plus dessiné (groupe quitté) : passé `HOLD_FRESH`, le masquage reprend.
        assert_eq!(hide_wait(&state, at(t0, 4_000), t0, HIDE), Some(HOLD_POLL));
        assert_eq!(hide_wait(&state, at(t0, 5_000), t0, HIDE), None);
    }

    #[test]
    fn une_saisie_oubliee_focalisee_cesse_de_retenir_apres_une_minute_sans_geste() {
        let t0 = Instant::now();
        let mut state = HoldState::default();
        state.report(true, t0);
        state.report(true, at(t0, 59_000));
        assert_eq!(hide_wait(&state, at(t0, 59_000), t0, HIDE), Some(HOLD_POLL));
        state.report(true, at(t0, 60_000));
        assert_eq!(hide_wait(&state, at(t0, 60_000), t0, HIDE), None);
        // Un geste la réveille.
        state.note_activity(at(t0, 61_000));
        state.report(true, at(t0, 61_000));
        assert_eq!(hide_wait(&state, at(t0, 61_500), t0, HIDE), Some(HOLD_POLL));
    }

    #[test]
    fn le_geste_le_plus_recent_l_emporte_qu_il_vienne_du_lecteur_ou_du_chat() {
        let t0 = Instant::now();
        let mut state = HoldState::default();
        state.note_activity(t0);
        assert_eq!(
            hide_wait(&state, at(t0, 2_000), at(t0, 1_000), HIDE),
            Some(Duration::from_secs(2))
        );
    }
}
