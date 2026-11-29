//! G-3 : la course rejouée — « Configurer » d'une extension menait à la page des Plugins (rien ne
//! bougeait) quand la lecture du registre, à l'ouverture de la session, avait été refusée (serveur
//! qui redémarre) ou ne voyait pas encore l'extension (pas chargée, éteinte puis rallumée).
use std::time::{Duration, Instant};

use super::{ListState, Mount, RETRIES};

fn open_session(now: Instant) -> (ListState, u64) {
    let mut state = ListState::default();
    state.reset(true);
    let serial = state.ask(now);
    (state, serial)
}

#[test]
fn une_lecture_refusee_a_l_ouverture_n_etablit_pas_une_liste_vide() {
    let start = Instant::now();
    let (mut state, serial) = open_session(start);
    // Le serveur redémarre : la lecture est refusée.
    assert_eq!(state.refuse(serial), Some(RETRIES[0]));
    // Avant le correctif : liste vide ÉTABLIE → la prise rendait `None`, l'admin retombait sur Plugins.
    assert!(!state.settled);
    assert_eq!(state.mount(false, true, start), Mount::Host);
    // La relance part d'elle-même et répond : la page se monte.
    let again = state.ask(start + RETRIES[0]);
    assert!(state.accept(again));
    assert!(state.settled && state.confirmed);
}

#[test]
fn les_relances_s_espacent_puis_restent_a_trente_secondes() {
    let start = Instant::now();
    let (mut state, mut serial) = open_session(start);
    let mut delays = Vec::new();
    for _ in 0..5 {
        delays.push(state.refuse(serial).unwrap());
        serial = state.ask(start);
    }
    let secs: Vec<u64> = delays.iter().map(Duration::as_secs).collect();
    assert_eq!(secs, [2, 5, 15, 30, 30]);
}

#[test]
fn un_refus_depasse_par_une_demande_plus_recente_ne_relance_rien() {
    let start = Instant::now();
    let (mut state, old) = open_session(start);
    let newer = state.ask(start);
    assert_eq!(state.refuse(old), None);
    assert!(state.pending, "la demande plus récente reste en vol");
    assert!(state.accept(newer));
}

#[test]
fn une_page_inconnue_d_une_liste_ancienne_se_relit_avant_d_etre_dite_absente() {
    let start = Instant::now();
    let (mut state, serial) = open_session(start);
    // La liste lue à l'ouverture ne connaissait pas l'extension (pas encore chargée).
    assert!(state.accept(serial));
    // Tout de suite après la lecture : la liste fait foi.
    assert_eq!(
        state.mount(false, true, start + Duration::from_millis(500)),
        Mount::Nothing
    );
    // L'extension allumée depuis, « Configurer » une minute plus tard : on relit d'abord.
    let later = start + Duration::from_secs(60);
    assert_eq!(state.mount(false, true, later), Mount::RefreshThenHost);
    state.ask(later);
    // Pendant la relecture : l'hôte attend, il ne dit pas « introuvable ».
    assert_eq!(state.mount(false, true, later), Mount::Host);
    assert!(!state.may_say_missing());
}

#[test]
fn une_liste_refusee_n_est_jamais_sure() {
    let start = Instant::now();
    let (mut state, serial) = open_session(start);
    assert!(state.accept(serial));
    let again = state.ask(start + Duration::from_secs(40));
    state.refuse(again);
    assert!(!state.sure(start + Duration::from_secs(40)));
    assert!(state.stale(start + Duration::from_secs(40)));
    assert_eq!(
        state.mount(false, true, start + Duration::from_secs(40)),
        Mount::RefreshThenHost
    );
}

#[test]
fn une_page_connue_se_monte_toujours_et_sans_session_rien_ne_se_relit() {
    let now = Instant::now();
    let (state, _) = open_session(now);
    assert_eq!(state.mount(true, true, now), Mount::Host);
    let mut none = ListState::default();
    none.reset(false);
    assert_eq!(none.mount(false, false, now), Mount::Nothing);
}
