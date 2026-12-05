//! Une lecture locale rapportée en direct (vague 4M, M-12 et M-13) : quand l'arrêt solde la file,
//! et quand la file repart vers le serveur.

use super::local_live::{RESYNC_DEBOUNCE_MS, ResyncFacts, ResyncTrigger, live_stop_settles_queue};

const ONLINE: ResyncFacts = ResyncFacts {
    online: true,
    offline: false,
    signed_in: true,
    playing: false,
};
const OFFLINE: ResyncFacts = ResyncFacts {
    online: false,
    offline: true,
    signed_in: true,
    playing: false,
};
/// « Pas encore sondé » : ni en ligne ni hors ligne.
const CHECKING: ResyncFacts = ResyncFacts {
    online: false,
    offline: false,
    signed_in: true,
    playing: false,
};

fn playing(facts: ResyncFacts) -> ResyncFacts {
    ResyncFacts { playing: true, ..facts }
}

#[test]
fn only_a_playback_whose_start_and_stop_were_taken_settles_the_queue() {
    assert!(live_stop_settles_queue(true, true));
    // Arrêt refusé (serveur tombé pendant) : la file repartira.
    assert!(!live_stop_settles_queue(true, false));
    // Début refusé (commencée hors ligne, réseau revenu pendant) : Jellyfin n'a ni la date ni le compte
    // de la lecture — la file les porte, même si l'arrêt est passé.
    assert!(!live_stop_settles_queue(false, true));
    assert!(!live_stop_settles_queue(false, false));
}

#[test]
fn one_round_at_the_first_online_moment_then_after_each_offline_passage() {
    let mut trigger = ResyncTrigger::new();
    // Pas encore sondé : rien, la dette reste.
    assert!(!trigger.observe(CHECKING, 0));
    assert!(trigger.owed());
    assert!(trigger.observe(ONLINE, 100), "premier moment en ligne");
    assert!(!trigger.owed());
    // En ligne sans passage hors ligne : rien de plus.
    assert!(!trigger.observe(ONLINE, 100 + RESYNC_DEBOUNCE_MS * 4));
    // Hors ligne, puis de retour : un tour.
    assert!(!trigger.observe(OFFLINE, 30_000));
    assert!(trigger.owed());
    assert!(trigger.observe(ONLINE, 31_000));
}

#[test]
fn the_network_back_during_a_playback_stays_owed_until_the_playback_ends() {
    let mut trigger = ResyncTrigger::new();
    assert!(trigger.observe(ONLINE, 0));
    assert!(!trigger.observe(playing(OFFLINE), 10_000));
    // Le réseau revient PENDANT la lecture : pas de tour, mais la dette tient (avant la 4M, elle
    // tombait ici et la file attendait le lancement suivant).
    assert!(!trigger.observe(playing(ONLINE), 20_000));
    assert!(trigger.owed());
    assert!(!trigger.observe(playing(ONLINE), 30_000));
    // La lecture finie, le prochain signal de la connectivité lance le tour.
    assert!(trigger.observe(ONLINE, 40_000));
    assert!(!trigger.owed());
}

#[test]
fn never_without_a_session_nor_twice_within_the_guard_delay() {
    let mut trigger = ResyncTrigger::new();
    let signed_out = ResyncFacts {
        signed_in: false,
        ..ONLINE
    };
    assert!(!trigger.observe(signed_out, 0));
    assert!(trigger.observe(ONLINE, 1_000));
    assert!(!trigger.observe(OFFLINE, 1_500));
    // De retour 2 s après le tour : trop tôt, la dette reste pour le signal suivant.
    assert!(!trigger.observe(ONLINE, 3_000));
    assert!(trigger.owed());
    assert!(trigger.observe(ONLINE, 1_000 + RESYNC_DEBOUNCE_MS));
}
