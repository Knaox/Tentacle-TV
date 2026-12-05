//! La rubrique « Suggestions pour la suite » de la page d'une playlist (S1205) : les règles pures.

use super::page::{PAGE_RETRY_MS, PageLot, PageView, Tap, adoption, page_due, page_view, tap};
use super::tail::{record_lot, shown_lot};
use super::*;
use crate::octave::door::{QueueView, queue_view};
use crate::octave::playability::PlayabilityBook;
use crate::octave::queue::{CreateQueueOptions, QueueItem, create_queue};
use crate::octave::track::fixtures::{external, library};

pub(super) const ON: Conditions = Conditions {
    enabled: true,
    capability: true,
    online: true,
};

pub(super) fn playlist(n: usize, context: &str) -> (QueueState, QueueUids) {
    let tracks: Vec<TrackRef> = (1..=n).map(|i| library(&format!("t{i}"))).collect();
    let mut uids = QueueUids::default();
    let options = CreateQueueOptions {
        context_id: Some(context.to_owned()),
        ..CreateQueueOptions::default()
    };
    let q = create_queue(
        &tracks,
        0,
        &options,
        &mut || 0.0,
        &mut uids,
        &PlayabilityBook::default(),
    );
    (q, uids)
}

pub(super) fn lot(from: usize) -> Vec<TrackRef> {
    (from..from + 5).map(|i| external(&format!("s{i}"))).collect()
}

/// Un lot de plus au bout de la file, noté comme une arrivée.
pub(super) fn arrive(
    q: &QueueState,
    state: &mut ContinuationState,
    tracks: &[TrackRef],
    uids: &mut QueueUids,
) -> QueueState {
    let next = continue_with(q, tracks, uids).expect("des titres neufs");
    record_lot(&next, &mut state.lots, next.items.len() - q.items.len());
    state.offered.extend(tracks.iter().map(|track| track.key().to_owned()));
    next
}

pub(super) fn keys<'a>(items: impl IntoIterator<Item = &'a QueueItem>) -> Vec<&'a str> {
    items.into_iter().map(|item| item.track.key()).collect()
}

pub(super) fn page_of(tracks: Vec<TrackRef>) -> ContinuationState {
    let mut state = ContinuationState::default();
    state.pages.insert(
        "pl1".to_owned(),
        PageLot {
            tracks,
            ..PageLot::default()
        },
    );
    state
}

pub(super) fn view_of(q: &QueueState) -> QueueView {
    queue_view(q, &PlayabilityBook::default())
}

fn own(n: usize) -> Vec<String> {
    (1..=n).map(|i| format!("jf:t{i}")).collect()
}

#[test]
fn le_bas_de_page_demande_cinq_titres_une_seule_fois() {
    let (q, state) = (QueueState::empty(), ContinuationState::default());
    assert_eq!(page_view(&q, &state, ON, "pl1"), PageView::Missing);
    let ask = page_due(&q, &state, ON, "pl1", &own(3), 0.0).expect("la rubrique va être vue");
    assert_eq!(ask.count, 5);
    assert_eq!(ask.seeds, ["jf:t1", "jf:t2", "jf:t3"]);
    assert_eq!(ask.exclude, ask.seeds, "les titres de la playlist ne se suggèrent pas");
    assert_eq!(ask.playlist_id.as_deref(), Some("pl1"));
    // En vol : pas de seconde demande. Reçue : la page la montre, et ne redemande plus.
    let mut state = page_of(Vec::new());
    state.pages.get_mut("pl1").unwrap().in_flight = true;
    assert_eq!(page_due(&q, &state, ON, "pl1", &own(3), 0.0), None);
    let state = page_of(lot(1));
    assert_eq!(page_due(&q, &state, ON, "pl1", &own(3), 0.0), None);
    assert!(matches!(page_view(&q, &state, ON, "pl1"), PageView::FromPage(tracks) if tracks.len() == 5));
    // Une playlist vide n'a pas de rubrique.
    assert_eq!(page_due(&q, &ContinuationState::default(), ON, "pl1", &[], 0.0), None);
}

#[test]
fn ce_que_la_seance_a_deja_suggere_est_exclu_de_la_demande_de_la_page() {
    let state = ContinuationState {
        offered: vec!["ext:demo:s1".to_owned()],
        ..Default::default()
    };
    let ask = page_due(&QueueState::empty(), &state, ON, "pl1", &own(2), 0.0).unwrap();
    assert_eq!(ask.exclude, ["ext:demo:s1", "jf:t1", "jf:t2"]);
}

#[test]
fn une_reponse_vide_ne_se_redemande_pas_avant_un_moment() {
    let mut state = page_of(Vec::new());
    state.pages.get_mut("pl1").unwrap().dry_at_ms = Some(1_000.0);
    let q = QueueState::empty();
    assert_eq!(page_due(&q, &state, ON, "pl1", &own(2), 2_000.0), None);
    assert!(page_due(&q, &state, ON, "pl1", &own(2), 1_000.0 + PAGE_RETRY_MS).is_some());
}

#[test]
fn ni_reglage_coupe_ni_capacite_absente_ni_hors_ligne_ni_repetition_pas_de_rubrique() {
    let state = page_of(lot(1));
    let (q, _) = playlist(3, "playlist:pl1");
    for when in [
        Conditions { enabled: false, ..ON },
        Conditions {
            capability: false,
            ..ON
        },
        Conditions { online: false, ..ON },
    ] {
        assert_eq!(page_view(&q, &state, when, "pl1"), PageView::Hidden);
        assert_eq!(
            page_due(&q, &ContinuationState::default(), when, "pl1", &own(3), 0.0),
            None
        );
        assert_eq!(adoption(&q, &state, when), None);
    }
    for repeat in [RepeatMode::All, RepeatMode::One] {
        let looping = QueueState { repeat, ..q.clone() };
        assert_eq!(page_view(&looping, &state, ON, "pl1"), PageView::Hidden);
        assert_eq!(
            page_due(&looping, &ContinuationState::default(), ON, "pl1", &own(3), 0.0),
            None
        );
        assert_eq!(adoption(&looping, &state, ON), None);
        // La répétition retenue sur une file VIDE cache aussi la rubrique.
        let idle = QueueState {
            repeat,
            ..QueueState::empty()
        };
        assert_eq!(page_view(&idle, &state, ON, "pl1"), PageView::Hidden);
    }
}

#[test]
fn la_file_lancee_depuis_la_playlist_adopte_le_lot_de_la_page_dans_son_ordre() {
    let state = page_of(lot(1));
    let (q, mut uids) = playlist(3, "playlist:pl1");
    let adopted = adoption(&q, &state, ON).expect("le lot de la page").to_vec();
    assert_eq!(adopted.len(), 5);
    let mut state = state;
    let q = arrive(&q, &mut state, &adopted, &mut uids);
    assert_eq!(
        keys(&q.items[3..]),
        [
            "ext:demo:s1",
            "ext:demo:s2",
            "ext:demo:s3",
            "ext:demo:s4",
            "ext:demo:s5"
        ]
    );
    // Adopté : la file ne l'adopte pas deux fois, et la page montre CE QUE LA FILE PORTE.
    assert_eq!(adoption(&q, &state, ON), None);
    assert!(
        matches!(page_view(&q, &state, ON, "pl1"), PageView::FromQueue(shown) if keys(shown.clone()) == keys(&q.items[3..]))
    );
    // Une file d'une AUTRE playlist, ou d'un album, n'adopte rien et ne change pas la page.
    let (other, _) = playlist(3, "playlist:pl2");
    assert_eq!(adoption(&other, &state, ON), None);
    let (album, _) = playlist(3, "album:a1");
    assert_eq!(adoption(&album, &state, ON), None);
    assert!(matches!(page_view(&other, &state, ON, "pl1"), PageView::FromPage(_)));
}

#[test]
fn toucher_un_titre_de_la_rubrique_y_saute_dans_la_file_de_la_playlist() {
    let mut state = ContinuationState::default();
    let (q, mut uids) = playlist(3, "playlist:pl1");
    let q = arrive(&q, &mut state, &lot(1), &mut uids);
    let book = PlayabilityBook::default();
    let tracks: Vec<TrackRef> = q.items[..3].iter().map(|item| item.track.clone()).collect();
    let tapped = tap(&q, &state, "pl1", "ext:demo:s3", &tracks, &mut uids, &book);
    assert_eq!(tapped, Some(Tap::Jump(q.items[5].uid.clone())));
    // Le saut : ce titre joue, les suivants de la rubrique restent à lire, puis d'autres seront dus.
    let jumped = crate::octave::queue::jump_to(&q, &q.items[5].uid).unwrap();
    assert_eq!(jumped.at_cursor().unwrap().track.key(), "ext:demo:s3");
    assert_eq!(keys(jumped.after_cursor()), ["ext:demo:s4", "ext:demo:s5"]);
    assert!(due(&jumped, &state, ON, &book).is_none(), "deux titres devant");
    let mut near = jumped.clone();
    near.cursor += 1;
    assert!(due(&near, &state, ON, &book).is_some(), "l'avant-dernier : cinq autres");
    assert_eq!(
        tap(&q, &state, "pl1", "ext:demo:absent", &tracks, &mut uids, &book),
        None
    );
}

#[test]
fn toucher_un_titre_de_la_rubrique_sans_file_de_cette_playlist_lance_la_playlist_puis_le_lot() {
    let state = page_of(lot(1));
    let (mut playing, mut uids) = playlist(2, "album:a1");
    playing.shuffle = true;
    let waiting = crate::octave::queue::enqueue(&playing, &[library("u1")], &mut uids).unwrap();
    let book = PlayabilityBook::default();
    let tracks: Vec<TrackRef> = (1..=3).map(|i| library(&format!("t{i}"))).collect();
    let Some(Tap::Launch(q, lot_uids)) = tap(&waiting, &state, "pl1", "ext:demo:s2", &tracks, &mut uids, &book) else {
        panic!("la file de la playlist se lance");
    };
    assert_eq!(q.context_id.as_deref(), Some("playlist:pl1"));
    assert_eq!(q.at_cursor().unwrap().track.key(), "ext:demo:s2");
    assert_eq!(
        keys(q.head()),
        ["jf:t1", "jf:t2", "jf:t3", "ext:demo:s1", "ext:demo:s2"]
    );
    // La file d'attente de l'utilisateur passe avant la suite ; les suivants de la rubrique après.
    assert_eq!(
        keys(q.after_cursor()),
        ["jf:u1", "ext:demo:s3", "ext:demo:s4", "ext:demo:s5"]
    );
    assert_eq!(lot_uids.len(), 5);
    assert!(q.shuffle, "l'aléatoire de la file reste ce qu'il était");
    assert_eq!(shown_lot(&q, &[lot_uids]).len(), 5, "la page montre le lot de la file");
}
