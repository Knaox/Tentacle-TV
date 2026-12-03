//! La SORTIE de l'app, vue des zones qui jouent. La coquille ne connaît pas le lecteur : chaque zone
//! qui joue dit ICI comment fermer sa lecture (la dernière position et l'arrêt partent au moteur) et
//! si elle a ENCORE quelque chose à lui dire ; la coquille ferme, attend, puis sort
//! (`tentacle-gpui-shell/src/exit.rs`).
//!
//! ```ignore
//! playback::on_app_leaving(Farewell { close: fermer_ma_lecture, pending: reste_t_il_a_dire }); // la zone
//! playback::close_for_exit(cx);                                                                  // la coquille
//! while playback::has_last_words() { … }
//! ```

use std::sync::Mutex;

use gpui::App;

/// Ce qu'une zone qui joue fait quand l'app s'en va.
#[derive(Clone, Copy)]
pub struct Farewell {
    /// Ferme la lecture en cours, s'il y en a une (sans rien attendre).
    pub close: fn(&mut App),
    /// Des rapports de cette zone attendent-ils encore de partir ?
    pub pending: fn() -> bool,
}

static FAREWELLS: Mutex<Vec<Farewell>> = Mutex::new(Vec::new());

fn all() -> Vec<Farewell> {
    FAREWELLS.lock().map(|list| list.clone()).unwrap_or_default()
}

/// Une zone qui joue s'inscrit (une fois, à son installation).
pub fn on_app_leaving(farewell: Farewell) {
    if let Ok(mut list) = FAREWELLS.lock() {
        list.push(farewell);
    }
}

/// L'app s'en va : chaque lecture se ferme.
pub fn close_for_exit(cx: &mut App) {
    for farewell in all() {
        (farewell.close)(cx);
    }
}

/// Une zone a encore quelque chose à dire au moteur.
pub fn has_last_words() -> bool {
    all().iter().any(|farewell| (farewell.pending)())
}
