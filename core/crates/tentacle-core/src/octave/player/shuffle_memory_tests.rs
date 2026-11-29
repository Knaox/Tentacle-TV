//! D-49 : l'aléatoire retenu PAR PLAYLIST, par la porte du lecteur (bureau) et par le geste vivant
//! (mobile, TV), et gardé dans la base de l'appareil d'un lancement à l'autre.

use serde_json::{Value, json};

use super::rig::{Rig, track};
use crate::octave::shuffle_memory;
use crate::storage::{Storage, StorageLocation};

/// L'aléatoire de la file en cours (`liveQueue`).
fn shuffle(rig: &Rig) -> bool {
    rig.host.ask(json!({ "domain": "octave", "type": "liveQueue" }))["data"]["queue"]["shuffle"]
        .as_bool()
        .expect("l'aléatoire de la file")
}

fn play(rig: &Rig, context: &str, index: usize) -> Value {
    rig.act(json!({ "do": "playList", "tracks": [track(0), track(1), track(2)], "index": index, "contextId": context }))
}

fn set_shuffle(rig: &Rig, on: bool) {
    rig.act(json!({ "do": "queue", "gesture": { "type": "setShuffle", "on": on } }));
}

#[test]
fn relancer_un_titre_de_la_playlist_reprend_en_aleatoire() {
    let rig = Rig::new(3);
    play(&rig, "playlist:a", 0);
    assert!(!shuffle(&rig));
    set_shuffle(&rig, true);
    // Un album ensuite, sans aléatoire.
    play(&rig, "album:x", 0);
    set_shuffle(&rig, false);
    // Retour à « a » par un de ses titres : en aléatoire, le titre cliqué en tête.
    let told = play(&rig, "playlist:a", 2);
    assert!(shuffle(&rig));
    assert_eq!(told["snapshot"]["current"]["title"], "Titre 2");
}

#[test]
fn eteint_dans_la_playlist_il_y_reste_eteint() {
    let rig = Rig::new(3);
    play(&rig, "playlist:a", 0);
    set_shuffle(&rig, true);
    set_shuffle(&rig, false);
    play(&rig, "playlist:b", 0);
    set_shuffle(&rig, true);
    play(&rig, "playlist:a", 0);
    assert!(!shuffle(&rig), "« a » a été éteinte : elle repart éteinte");
    play(&rig, "playlist:b", 0);
    assert!(shuffle(&rig), "« b » a été allumée : elle repart allumée");
}

#[test]
fn une_playlist_jamais_jouee_garde_la_regle_de_cef() {
    let rig = Rig::new(3);
    play(&rig, "album:x", 0);
    set_shuffle(&rig, true);
    play(&rig, "playlist:neuve", 0);
    assert!(shuffle(&rig), "l'aléatoire en cours continue, comme CEF");
}

#[test]
fn aleatoire_d_une_tete_de_playlist_est_retenu() {
    let rig = Rig::new(3);
    rig.act(json!({ "do": "playShuffled", "tracks": [track(0), track(1), track(2)], "contextId": "playlist:a" }));
    play(&rig, "playlist:b", 0);
    set_shuffle(&rig, false);
    play(&rig, "playlist:a", 0);
    assert!(shuffle(&rig));
}

#[test]
fn un_album_garde_la_regle_de_cef() {
    let rig = Rig::new(3);
    play(&rig, "album:x", 0);
    set_shuffle(&rig, true);
    play(&rig, "album:y", 0);
    assert!(shuffle(&rig), "l'aléatoire en cours continue, comme CEF");
    set_shuffle(&rig, false);
    play(&rig, "album:x", 0);
    assert!(!shuffle(&rig), "rien n'est retenu pour un album");
}

#[test]
fn le_geste_vivant_du_mobile_suit_la_meme_regle() {
    let rig = Rig::new(3);
    let live = |gesture: Value| {
        rig.host
            .ask(json!({ "domain": "octave", "type": "liveGesture", "gesture": gesture }))
    };
    let launch = |context: &str| {
        live(json!({ "type": "launch", "tracks": [track(0), track(1)], "startIndex": 0, "contextId": context }))
    };
    launch("playlist:a");
    live(json!({ "type": "setShuffle", "on": true }));
    launch("album:x");
    live(json!({ "type": "setShuffle", "on": false }));
    launch("playlist:a");
    assert!(shuffle(&rig));
}

#[test]
fn retenu_apres_fermeture_complete_de_l_app() {
    let dir = std::env::temp_dir().join(format!("tentacle-shuffle-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let location = StorageLocation::File(dir.join("core.db").to_string_lossy().into_owned());
    {
        let storage = Storage::open(&location, 1).expect("base ouverte");
        shuffle_memory::write(&storage, 1, "u1", "playlist:a", true).expect("écrit");
    }
    // L'app est refermée puis relancée : une base rouverte du même fichier.
    let storage = Storage::open(&location, 2).expect("base rouverte");
    assert_eq!(
        shuffle_memory::read(&storage, "u1", "playlist:a").expect("lue"),
        Some(true)
    );
    assert_eq!(
        shuffle_memory::read(&storage, "u2", "playlist:a").expect("lue"),
        None,
        "par compte"
    );
    shuffle_memory::write(&storage, 3, "u1", "playlist:a", false).expect("écrit");
    assert_eq!(
        shuffle_memory::read(&storage, "u1", "playlist:a").expect("lue"),
        Some(false)
    );
    drop(storage);
    let _ = std::fs::remove_dir_all(&dir);
}
