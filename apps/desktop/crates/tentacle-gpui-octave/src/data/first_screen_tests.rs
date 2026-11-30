use serde_json::json;

use super::first_screen_art;
use crate::data::for_you::ForYou;
use crate::data::models::{Album, Playlist, Track};
use crate::data::music::Home;

fn track(key: &str, art: &str) -> serde_json::Value {
    json!({ "key": key, "title": key, "artists": [], "artworkUrl": art, "availability": "library" })
}

fn album(key: &str, art: &str) -> serde_json::Value {
    json!({ "key": key, "title": key, "artists": [], "artworkUrl": art })
}

#[test]
fn le_premier_ecran_demande_les_adresses_que_ses_vues_demanderont() {
    let mix = json!({ "id": "artist:a", "artist": "A", "artistNames": ["A"],
        "tracks": [track("m1", "/art/1"), track("m2", "/art/2"), track("m3", "/art/3"), track("m4", "/art/4")] });
    let home = Home {
        recently_played: Track::list(Some(&json!([track("t1", "/art/1"), track("t2", "/art/9")]))),
        recently_added: Album::list(Some(&json!([album("n1", "/art/7")]))),
        most_played: Vec::new(),
        playlists: Vec::new(),
        for_you: ForYou::read(Some(
            &json!({ "mixes": [mix], "recentAlbums": [album("r1", "/art/5")] }),
        )),
        ..Home::default()
    };
    let rail = Playlist::list(Some(
        &json!([{ "jellyfinId": "p1", "name": "Essai", "artworkUrl": "/art/8" }]),
    ));
    assert_eq!(
        first_screen_art(&home, &rail),
        [
            // Les raccourcis : des vignettes.
            "/art/1?size=128",
            "/art/9?size=128",
            // La mosaïque du mix : quatre vignettes (la première est déjà demandée).
            "/art/2?size=128",
            "/art/3?size=128",
            "/art/4?size=128",
            // « Vos albums du moment » : la pochette en grand. La troisième étagère n'est pas au premier écran.
            "/art/5",
            // Le rail : la vignette de chaque playlist.
            "/art/8?size=128",
        ]
    );
}

#[test]
fn un_accueil_vide_ne_demande_rien() {
    assert!(first_screen_art(&Home::default(), &[]).is_empty());
}

#[test]
fn sans_mix_les_deux_etageres_d_albums_sont_au_premier_ecran() {
    let home = Home {
        recently_added: Album::list(Some(&json!([album("n1", "/art/7")]))),
        for_you: ForYou::read(Some(&json!({ "recentAlbums": [album("r1", "/art/5")] }))),
        ..Home::default()
    };
    assert_eq!(first_screen_art(&home, &[]), ["/art/5", "/art/7"]);
}
