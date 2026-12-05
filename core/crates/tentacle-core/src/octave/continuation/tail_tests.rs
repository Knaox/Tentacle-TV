//! La queue de la file (S1205) : les lots, l'aléatoire, la répétition, les rubriques de la file, Enrichir intact.

use serde_json::json;

use super::enrich::SUGGESTION_FIELD;
use super::page::{PageView, adoption, page_view, shown_by_queue};
use super::page_tests::{ON, arrive, keys, lot, page_of, playlist, view_of};
use super::tail::{is_continued, record_lot, shown_lot, without_upcoming};
use super::*;
use crate::octave::door::QueueView;
use crate::octave::playability::PlayabilityBook;
use crate::octave::queue::{
    CreateQueueOptions, QueueGesture, apply_gesture, create_queue, move_upcoming, set_shuffle, wrap_to_start,
};
use crate::octave::track::fixtures::library;

#[test]
fn apres_le_dernier_titre_la_lecture_passe_au_premier_de_la_rubrique() {
    let mut state = page_of(lot(1));
    let (q, mut uids) = playlist(2, "playlist:pl1");
    let mut q = arrive(&q, &mut state, &lot(1), &mut uids);
    q.cursor = 1;
    let book = PlayabilityBook::default();
    let step = apply_gesture(&q, &QueueGesture::Advance { auto: true }, &mut uids, &book, &mut || 0.0);
    let next = step.queue.expect("la lecture continue");
    let current = next.at_cursor().unwrap();
    assert_eq!(current.track.key(), "ext:demo:s1");
    assert!(is_continued(current));
    // La page marque ce titre dans la rubrique : le lot montré est celui où est la lecture.
    let shown = shown_lot(&next, &state.lots);
    assert_eq!(shown.len(), 5);
    assert_eq!(shown[0].uid, current.uid);
}

#[test]
fn cinq_puis_cinq_autres_la_page_suit_le_lot_en_cours_la_file_garde_tout() {
    let mut state = ContinuationState::default();
    let (q, mut uids) = playlist(2, "playlist:pl1");
    let mut q = arrive(&q, &mut state, &lot(1), &mut uids);
    let book = PlayabilityBook::default();
    // Sur la playlist : le premier lot, encore à lire.
    assert_eq!(keys(shown_lot(&q, &state.lots))[0], "ext:demo:s1");
    // L'avant-dernier du lot : cinq autres sont dus, sans doublon de la file ni de la séance.
    q.cursor = 5;
    let ask = due(&q, &state, ON, &book).expect("cinq autres");
    assert!(ask.exclude.contains(&"ext:demo:s5".to_owned()));
    let mut q = arrive(&q, &mut state, &lot(6), &mut uids);
    assert_eq!(q.items.len(), 12, "la file garde tout");
    assert_eq!(state.lots.len(), 2);
    // Tant que la lecture est dans le premier lot, la page montre le premier lot.
    for cursor in [5, 6] {
        q.cursor = cursor;
        assert_eq!(
            keys(shown_lot(&q, &state.lots)),
            keys(&q.items[2..7]),
            "curseur {cursor}"
        );
    }
    // La lecture entre dans le nouveau lot : la page montre celui-là — pas une liste qui s'allonge.
    q.cursor = 7;
    assert_eq!(keys(shown_lot(&q, &state.lots)), keys(&q.items[7..12]));
    // Ce lot devient celui de la page : la file quittée, la page le montre encore.
    let (id, tracks) = shown_by_queue(&q, &state).expect("un lot neuf pour la page");
    assert_eq!((id.as_str(), tracks.len()), ("pl1", 5));
    state.pages.entry(id).or_default().tracks = tracks;
    assert_eq!(shown_by_queue(&q, &state), None, "le même lot ne se réécrit pas");
    let idle = QueueState::empty();
    assert!(
        matches!(page_view(&idle, &state, ON, "pl1"), PageView::FromPage(tracks) if tracks[0].key() == "ext:demo:s6")
    );
}

#[test]
fn un_lot_dont_un_titre_est_retire_reste_ce_lot_et_un_lot_vide_n_est_plus_montre() {
    let mut state = ContinuationState::default();
    let (q, mut uids) = playlist(1, "playlist:pl1");
    let q = arrive(&q, &mut state, &lot(1), &mut uids);
    let q = arrive(&q, &mut state, &lot(6), &mut uids);
    let gone = q.items[2].uid.clone();
    let q = crate::octave::queue::remove_item(&q, &gone).unwrap();
    assert_eq!(keys(shown_lot(&q, &state.lots)).len(), 4, "le lot sans le titre retiré");
    // Une file relancée oublie les lots d'avant.
    let (fresh, _) = playlist(1, "playlist:pl1");
    assert!(shown_lot(&fresh, &state.lots).is_empty());
    record_lot(&fresh, &mut state.lots, 0);
    assert!(state.lots.is_empty());
}

#[test]
fn l_aleatoire_ne_bat_jamais_les_suggestions_elles_restent_apres_la_playlist() {
    let mut state = ContinuationState::default();
    let (q, mut uids) = playlist(6, "playlist:pl1");
    let q = arrive(&q, &mut state, &lot(1), &mut uids);
    let mut draws = [0.9, 0.1, 0.7, 0.3, 0.5, 0.2].into_iter().cycle();
    let mixed = set_shuffle(&q, true, &mut || draws.next().unwrap()).expect("l'aléatoire s'allume");
    assert_eq!(keys(&mixed.items[6..]), keys(&q.items[6..]), "le lot, dans son ordre");
    assert_ne!(keys(&mixed.items[1..6]), keys(&q.items[1..6]), "la playlist est battue");
    let mut sorted = keys(&mixed.items[..6]);
    sorted.sort_unstable();
    assert_eq!(
        sorted,
        ["jf:t1", "jf:t2", "jf:t3", "jf:t4", "jf:t5", "jf:t6"],
        "que des titres de la playlist avant les suggestions"
    );
    // Éteint : l'ordre de la playlist revient, les suggestions toujours au bout.
    let back = set_shuffle(&mixed, false, &mut || 0.0).unwrap();
    assert_eq!(keys(&back.items), keys(&q.items));
}

#[test]
fn la_repetition_allumee_retire_les_suggestions_a_lire_et_reboucle_sur_la_playlist_seule() {
    let mut state = ContinuationState::default();
    let (q, mut uids) = playlist(2, "playlist:pl1");
    let mut q = arrive(&q, &mut state, &lot(1), &mut uids);
    let book = PlayabilityBook::default();
    // Sur la playlist : « tout répéter » retire le lot.
    let step = apply_gesture(&q, &QueueGesture::CycleRepeat, &mut uids, &book, &mut || 0.0);
    let looping = step.queue.unwrap();
    assert_eq!(looping.repeat, RepeatMode::All);
    assert_eq!(keys(&looping.items), ["jf:t1", "jf:t2"]);
    assert_eq!(looping.original.len(), 2);
    // Sur une suggestion : celles d'après partent, et la fin reboucle sur la playlist, sans les suggestions jouées.
    q.cursor = 3;
    let looping = apply_gesture(&q, &QueueGesture::CycleRepeat, &mut uids, &book, &mut || 0.0)
        .queue
        .unwrap();
    assert_eq!(keys(&looping.items), ["jf:t1", "jf:t2", "ext:demo:s1", "ext:demo:s2"]);
    let wrapped = wrap_to_start(&looping);
    assert_eq!((keys(&wrapped.items), wrapped.cursor), (vec!["jf:t1", "jf:t2"], 0));
    // Répétition coupée de nouveau (un → coupée) : rien ne se retire.
    let one = QueueState {
        repeat: RepeatMode::One,
        ..q.clone()
    };
    let off = apply_gesture(&one, &QueueGesture::CycleRepeat, &mut uids, &book, &mut || 0.0)
        .queue
        .unwrap();
    assert_eq!((off.repeat, off.items.len()), (RepeatMode::Off, 7));
    assert_eq!(without_upcoming(&playlist(2, "playlist:pl1").0), None);
}

#[test]
fn la_file_range_les_suggestions_a_part_et_une_entree_ne_change_pas_de_file() {
    let mut state = ContinuationState::default();
    let (q, mut uids) = playlist(3, "playlist:pl1");
    let q = arrive(&q, &mut state, &lot(1), &mut uids);
    let view: QueueView = view_of(&q);
    assert_eq!(view.context_queue.len(), 2, "la suite de la playlist, seule");
    assert_eq!(view.suggested_queue.len(), 5, "les suggestions, à part");
    let json = serde_json::to_value(&view).unwrap();
    assert_eq!(json["suggestedQueue"].as_array().map(Vec::len), Some(5));
    let plain = serde_json::to_value(view_of(&playlist(3, "playlist:pl1").0)).unwrap();
    assert!(plain.get("suggestedQueue").is_none(), "la forme d'avant ne bouge pas");
    // Le dernier titre de la playlist ne descend pas dans les suggestions ; la première suggestion ne monte pas.
    assert_eq!(move_upcoming(&q, &q.items[2].uid, 4), None);
    assert_eq!(move_upcoming(&q, &q.items[3].uid, -1), None);
    let moved = move_upcoming(&q, &q.items[3].uid, 1).expect("dans sa rubrique");
    assert_eq!(keys(&moved.items[2..5]), ["jf:t3", "ext:demo:s2", "ext:demo:s1"]);
}

#[test]
fn une_suggestion_d_enrichir_reste_un_titre_de_la_playlist_affichee() {
    let enriched = TrackRef::new(library("e1").with([(SUGGESTION_FIELD.to_owned(), json!("sg1"))]));
    let tracks = vec![library("t1"), library("t2"), enriched];
    let mut uids = QueueUids::default();
    let options = CreateQueueOptions {
        context_id: Some("playlist:pl1".to_owned()),
        ..CreateQueueOptions::default()
    };
    let book = PlayabilityBook::default();
    let q = create_queue(&tracks, 0, &options, &mut || 0.0, &mut uids, &book);
    let last = &q.items[2];
    assert!(last.suggested, "marquée, comme avant");
    assert!(!is_continued(last), "mais pas une suggestion de la lecture continue");
    // Elle reste dans la suite de la playlist, se bat avec elle, reboucle avec elle, et n'est pas un lot.
    let view = view_of(&q);
    assert_eq!((view.context_queue.len(), view.suggested_queue.len()), (2, 0));
    assert!(shown_lot(&q, &[]).is_empty());
    assert_eq!(without_upcoming(&q), None);
    let looping = QueueState {
        repeat: RepeatMode::All,
        cursor: 2,
        ..q.clone()
    };
    assert_eq!(wrap_to_start(&looping).items.len(), 3);
    // Et la file qui ne porte qu'elle adopte bien le lot de la page.
    assert!(adoption(&q, &page_of(lot(1)), ON).is_some());
}
