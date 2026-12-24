//! LE FILM JOUE À PART, dans sa petite fenêtre au-dessus des pages (l'incrustation). QUI ANIME, alors ? Elle, et elle
//! seule : elle rapetisse quand on quitte le lecteur, elle grandit quand on y revient. La page, elle, change dessous
//! d'un coup : ni voyage, ni attente, ni repli (24/12, Damien : « y'a une double animation »). Le lecteur le dit, la
//! coquille le lit à chaque navigation.
use std::cell::Cell;

thread_local! {
    static APART: Cell<bool> = const { Cell::new(false) };
}

/// Le lecteur : AVANT la navigation qui réduit le film ; faux une fois la page du lecteur retrouvée, ou la lecture finie.
pub fn set_film_apart(apart: bool) {
    APART.set(apart);
}

pub fn film_apart() -> bool {
    APART.get()
}
