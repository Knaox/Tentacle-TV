//! La règle de ce que la mise à jour ferme (`settle`), cas par cas.
use super::{Page, Scene, Settle, plays, settle};

fn at(path: &str, music: bool, in_group: bool) -> Settle {
    settle(Scene { path, music, in_group })
}

#[test]
fn the_player_and_its_pip_are_always_closed_whatever_the_page() {
    // Le PiP joue depuis n'importe quelle page : la porte se demande toujours (elle ne fait rien à vide).
    for path in ["/", "/library/films", "/watch/abc", "/octave", "/about", ""] {
        assert!(at(path, false, false).close_players, "{path}");
    }
}

#[test]
fn a_page_that_plays_is_left() {
    assert_eq!(at("/watch/abc", false, false).page, Page::Back);
    assert_eq!(at("/trailer", false, false).page, Page::Back);
    assert_eq!(at("/dev/lecture", false, false).page, Page::Back);
    // Octave : ses pages se suivent, revenir en arrière y laisserait la musique.
    assert_eq!(at("/octave", true, false).page, Page::Home);
    assert_eq!(at("/octave/album/1", false, false).page, Page::Home);
    // Une page qui ne joue rien reste (la relance y revient).
    assert_eq!(at("/library/films", false, false).page, Page::Stay);
    assert_eq!(at("/", false, false).page, Page::Stay);
    // Une musique qui jouerait hors d'Octave : l'accueil aussi.
    assert_eq!(at("/library/films", true, false).page, Page::Home);
}

#[test]
fn a_watch_together_session_is_left_only_when_there_is_one() {
    assert!(at("/watch/abc", false, true).leave_group);
    assert!(at("/", false, true).leave_group);
    assert!(!at("/watch/abc", false, false).leave_group);
}

#[test]
fn only_pages_that_play_count_as_playing() {
    for path in ["/watch/x", "/trailer", "/dev/lecture", "/octave", "/octave/queue"] {
        assert!(plays(path), "{path}");
    }
    for path in ["/", "/watchlist", "/octaves", "/library/watch", "/trailers-admin"] {
        assert!(!plays(path), "{path}");
    }
}
