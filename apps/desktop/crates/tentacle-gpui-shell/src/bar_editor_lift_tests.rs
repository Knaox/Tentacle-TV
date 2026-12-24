use super::*;

fn keys(list: &str) -> Vec<String> {
    list.split_whitespace().map(str::to_owned).collect()
}

fn shuffle() -> Shuffle {
    let mut shuffle = Shuffle::default();
    shuffle.sync(keys("home lists lib-a lib-b plugin-x"), keys("favorites"));
    shuffle
}

/// Le milieu de la `at`-ième ligne.
fn middle(at: usize) -> f32 {
    slot(at) + ROW / 2.0
}

#[test]
fn dropped_anywhere_a_line_takes_the_place_it_showed() {
    // Partout, l'espace ENTRE deux lignes compris : avant le 24/12, lâcher là ne faisait rien.
    for from in 0..5 {
        for step in 0..=60 {
            let pointer = slot(0) - 20.0 + step as f32 * 5.0;
            let mut shuffle = shuffle();
            let key = shuffle.column()[from].clone();
            shuffle.grab(&key, middle(from));
            shuffle.drag(pointer);
            let shown = shuffle.waiting().expect("sa place l'attend");
            let before = keys("home lists lib-a lib-b plugin-x");
            let after = shuffle.drop().unwrap_or(before);
            let at = after.iter().position(|known| *known == key).expect("jamais perdue");
            assert_eq!((slot(at), after.len()), (shown, 5), "{key} lâchée à {pointer}");
        }
    }
}

#[test]
fn the_held_line_is_under_the_pointer_and_the_others_step_aside() {
    let mut shuffle = shuffle();
    shuffle.grab("home", middle(0));
    shuffle.drag(middle(2) + 3.0);
    let held = shuffle.line("home").expect("tenue");
    assert_eq!(held.y.value, slot(2) + 3.0);
    assert_eq!(shuffle.column(), keys("lists lib-a home lib-b plugin-x"));
    assert_eq!(shuffle.line("lists").expect("là").y.target, slot(0));
    assert!(shuffle.step(1.0 / 60.0, false), "elles y vont, elles n'y sautent pas");
    let aside = shuffle.line("lists").expect("là").y.value;
    assert!(aside < slot(1) && aside > slot(0));
}

#[test]
fn a_line_stays_inside_the_column() {
    let mut shuffle = shuffle();
    shuffle.grab("lib-a", middle(2));
    shuffle.drag(4000.0);
    assert_eq!(shuffle.line("lib-a").expect("là").y.value, slot(4));
    shuffle.drag(-4000.0);
    assert_eq!(shuffle.drop(), Some(keys("lib-a home lists lib-b plugin-x")));
}

#[test]
fn put_back_or_let_go_nothing_changes() {
    let mut shuffle = shuffle();
    shuffle.grab("home", middle(0));
    shuffle.drag(middle(3));
    shuffle.drag(middle(0));
    assert_eq!(shuffle.drop(), None);
    shuffle.grab("home", middle(0));
    shuffle.drag(middle(3));
    assert!(shuffle.cancel() && !shuffle.cancel());
    assert_eq!(shuffle.column(), keys("home lists lib-a lib-b plugin-x"));
    // Une ligne d'« Autres » ne se tient pas.
    shuffle.grab("favorites", 0.0);
    assert!(shuffle.held().is_none());
}

#[test]
fn an_answer_of_the_engine_never_takes_the_line_out_of_the_hand() {
    let mut shuffle = shuffle();
    shuffle.grab("home", middle(0));
    shuffle.drag(middle(1));
    shuffle.sync(keys("home lists lib-a lib-b plugin-x"), keys("favorites"));
    assert_eq!(shuffle.held(), Some("home"));
    assert_eq!(shuffle.drop(), Some(keys("lists home lib-a lib-b plugin-x")));
    // Une extension s'en va pendant ce temps : la liste d'abord.
    shuffle.grab("home", middle(1));
    shuffle.sync(keys("home lists lib-a lib-b"), keys("favorites"));
    assert!(shuffle.held().is_none());
}

#[test]
fn removed_a_line_glides_to_the_other_list_then_everything_rests() {
    let mut shuffle = shuffle();
    shuffle.sync(keys("home lists lib-a lib-b"), keys("favorites plugin-x"));
    let line = shuffle.line("plugin-x").expect("elle change de liste");
    assert_eq!(line.y.value, slot(4));
    assert!(line.y.target > shelf_cap(4));
    let images = (0..240).take_while(|_| shuffle.step(1.0 / 120.0, false)).count();
    assert!((10..120).contains(&images), "posé en moins d'une seconde : {images}");
    shuffle.sync(keys("home"), keys("lists"));
    assert!(!shuffle.step(1.0 / 120.0, true), "mouvement réduit : d'un coup");
}
