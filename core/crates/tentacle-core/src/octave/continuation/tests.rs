use serde_json::json;

use super::play_modes::{self, PlayModes};
use super::run::tracks_of;
use super::*;
use crate::octave::playability::PlayabilityBook;
use crate::octave::queue::{CreateQueueOptions, create_queue};
use crate::octave::track::fixtures::{external, library};

const ON: Conditions = Conditions {
    enabled: true,
    capability: true,
    online: true,
};

/// Une file de playlist de `n` titres, le curseur sur `at`.
fn queue(n: usize, at: i64, repeat: RepeatMode) -> (QueueState, QueueUids) {
    let tracks: Vec<TrackRef> = (1..=n).map(|i| library(&format!("t{i}"))).collect();
    let mut uids = QueueUids::default();
    let options = CreateQueueOptions {
        shuffle: Some(false),
        repeat: Some(repeat),
        context_id: Some("playlist:pl1".to_owned()),
    };
    let book = PlayabilityBook::default();
    let mut q = create_queue(&tracks, 0, &options, &mut || 0.0, &mut uids, &book);
    q.cursor = at;
    (q, uids)
}

fn keys(q: &QueueState) -> Vec<&str> {
    q.items.iter().map(|item| item.track.key()).collect()
}

#[test]
fn rien_tant_qu_il_reste_plus_d_un_titre_apres_le_courant() {
    let (q, _) = queue(5, 2, RepeatMode::Off);
    assert_eq!(
        due(&q, &ContinuationState::default(), ON, &PlayabilityBook::default()),
        None
    );
}

#[test]
fn l_avant_dernier_titre_demande_cinq_suggestions_sans_doublon_de_la_file() {
    let (q, _) = queue(5, 3, RepeatMode::Off);
    let ask = due(&q, &ContinuationState::default(), ON, &PlayabilityBook::default()).expect("demande due");
    assert_eq!(ask.count, 5);
    assert_eq!(ask.seeds, ["jf:t1", "jf:t2", "jf:t3", "jf:t4", "jf:t5"]);
    assert_eq!(ask.exclude, ask.seeds, "toute la file est exclue");
    assert_eq!(ask.playlist_id.as_deref(), Some("pl1"));
    // Le corps part tel que le contrat le décrit.
    let body = serde_json::to_value(&ask).unwrap();
    assert_eq!(body["playlistId"], "pl1");
    assert!(body.get("seeds").is_some() && body.get("exclude").is_some());
}

#[test]
fn la_repetition_ne_demande_jamais_rien() {
    for repeat in [RepeatMode::All, RepeatMode::One] {
        let (q, _) = queue(3, 2, repeat);
        assert_eq!(
            due(&q, &ContinuationState::default(), ON, &PlayabilityBook::default()),
            None
        );
    }
}

#[test]
fn ni_reglage_coupe_ni_serveur_sans_capacite_ni_hors_ligne_ni_demande_en_vol() {
    let (q, _) = queue(3, 2, RepeatMode::Off);
    let book = PlayabilityBook::default();
    let state = ContinuationState::default();
    for when in [
        Conditions { enabled: false, ..ON },
        Conditions {
            capability: false,
            ..ON
        },
        Conditions { online: false, ..ON },
    ] {
        assert_eq!(due(&q, &state, when, &book), None);
    }
    let busy = ContinuationState {
        in_flight: true,
        ..Default::default()
    };
    assert_eq!(due(&q, &busy, ON, &book), None);
}

#[test]
fn les_suggestions_s_enfilent_marquees_puis_cinq_autres_a_l_approche_de_leur_fin() {
    let (q, mut uids) = queue(3, 2, RepeatMode::Off);
    let first: Vec<TrackRef> = (1..=5).map(|i| external(&format!("s{i}"))).collect();
    let q = continue_with(&q, &first, &mut uids).expect("cinq titres au bout");
    assert_eq!(q.items.len(), 8);
    assert!(q.items[3..].iter().all(|item| item.suggested));
    assert!(q.items[..3].iter().all(|item| !item.suggested));
    let mut state = ContinuationState {
        offered: first.iter().map(|t| t.key().to_owned()).collect(),
        ..Default::default()
    };
    let book = PlayabilityBook::default();
    // Cinq titres devant : rien.
    assert_eq!(due(&q, &state, ON, &book), None);
    // L'avant-dernière suggestion : cinq autres, graines = les titres d'origine, exclusions = file + séance.
    let mut near_end = q.clone();
    near_end.cursor = 6;
    let ask = due(&near_end, &state, ON, &book).expect("cinq autres");
    assert_eq!(ask.seeds, ["jf:t1", "jf:t2", "jf:t3"]);
    assert_eq!(ask.exclude.len(), 8);
    // Une suggestion retirée de la file reste exclue (la séance s'en souvient).
    near_end.items.remove(3);
    state.offered.push("ext:demo:retire".to_owned());
    let ask = due(&near_end, &state, ON, &book).unwrap();
    assert!(ask.exclude.contains(&"ext:demo:s1".to_owned()));
    assert!(ask.exclude.contains(&"ext:demo:retire".to_owned()));
}

#[test]
fn un_titre_deja_dans_la_file_ne_s_enfile_pas_deux_fois() {
    let (q, mut uids) = queue(3, 2, RepeatMode::Off);
    let tracks = vec![library("t1"), external("s1"), external("s1")];
    let next = continue_with(&q, &tracks, &mut uids).unwrap();
    assert_eq!(keys(&next), ["jf:t1", "jf:t2", "jf:t3", "ext:demo:s1"]);
    assert_eq!(continue_with(&next, &[library("t2")], &mut uids), None);
}

#[test]
fn une_reponse_vide_ne_redemande_pas_pour_la_meme_fin_de_file() {
    let (q, mut uids) = queue(3, 2, RepeatMode::Off);
    let book = PlayabilityBook::default();
    let dry = ContinuationState {
        dry_at: q.items.last().map(|item| item.uid.clone()),
        ..Default::default()
    };
    assert_eq!(due(&q, &dry, ON, &book), None);
    // Un titre ajouté change la fin de la file : la demande se rouvre.
    let longer = continue_with(&q, &[library("t9")], &mut uids).unwrap();
    let mut at_end = longer.clone();
    at_end.cursor = 3;
    assert!(due(&at_end, &dry, ON, &book).is_some());
}

#[test]
fn une_file_toute_suggeree_donne_pour_graines_ce_qui_a_ete_joue() {
    let (q, mut uids) = queue(1, 0, RepeatMode::Off);
    let mut q = continue_with(&q, &[external("s1"), external("s2")], &mut uids).unwrap();
    q.items.remove(0);
    q.original.remove(0);
    q.cursor = 0;
    let ask = request_of(&q, &ContinuationState::default());
    assert_eq!(ask.seeds, ["ext:demo:s1"]);
    assert_eq!(ask.playlist_id.as_deref(), Some("pl1"));
}

#[test]
fn seuls_les_titres_avec_une_cle_se_lisent_d_une_reponse() {
    let answer = json!({ "tracks": [
        { "key": "jf:a", "title": "A", "artists": [] },
        { "key": "", "title": "vide" },
        "pas un objet",
        { "title": "sans clé" }
    ], "library": 1, "external": 0 });
    let tracks = tracks_of(&answer);
    assert_eq!(tracks.len(), 1);
    assert_eq!(tracks[0].key(), "jf:a");
    assert!(tracks_of(&json!({})).is_empty());
}

#[test]
fn un_titre_suggere_garde_sa_marque_en_json_et_un_autre_n_en_porte_pas() {
    let (q, mut uids) = queue(1, 0, RepeatMode::Off);
    let q = continue_with(&q, &[external("s1")], &mut uids).unwrap();
    let json = serde_json::to_value(&q.items).unwrap();
    assert!(json[0].get("suggested").is_none(), "la forme d'avant ne bouge pas");
    assert_eq!(json[1]["suggested"], true);
}

#[test]
fn les_modes_retenus_se_relisent_et_ne_touchent_pas_une_file_en_cours() {
    let modes = PlayModes {
        shuffle: true,
        repeat: RepeatMode::All,
    };
    let text = play_modes::to_text(modes);
    assert_eq!(
        text, r#"{"shuffle":true,"repeat":"all"}"#,
        "la forme du web et du mobile"
    );
    assert_eq!(play_modes::parse(Some(&text)), Some(modes));
    assert_eq!(
        play_modes::parse(Some(r#"{"repeat":"bizarre"}"#)),
        Some(PlayModes {
            shuffle: false,
            repeat: RepeatMode::Off
        })
    );
    assert_eq!(play_modes::parse(Some("pas du json")), None);
    assert_eq!(play_modes::parse(None), None);
    let mut empty = QueueState::empty();
    assert!(play_modes::restore_into(&mut empty, modes));
    assert_eq!(empty.repeat, RepeatMode::All);
    assert!(empty.shuffle);
    let (mut playing, _) = queue(2, 0, RepeatMode::Off);
    assert!(
        !play_modes::restore_into(&mut playing, modes),
        "une file en cours garde les siens"
    );
    assert_eq!(playing.repeat, RepeatMode::Off);
}
