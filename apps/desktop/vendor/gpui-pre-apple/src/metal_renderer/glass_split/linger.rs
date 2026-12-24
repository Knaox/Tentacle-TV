//! TENTACLE (retouche n° 1, « Mue ») — ce qui PART s'attarde. Un verre retiré, une couche retirée le sont à l'instant ; la
//! page qui montre ce qu'ils cachaient n'est à l'écran qu'une ou deux trames plus tard (`present`) : la barre perdait son
//! texte, le portrait d'un profil disparaissait sur l'accueil, le temps d'un éclair. L'hôte les garde donc un instant en
//! place ; c'est ici qu'on les retire, même si l'app ne dessine plus rien.
use std::cell::Cell;
use std::time::Duration;

use dispatch2::{DispatchQueue, DispatchTime};

use super::{sync, with_host};

/// Trois trames à 120 Hz, deux et demie à 60 : la page a eu le temps d'arriver.
pub const LINGER: Duration = Duration::from_millis(40);

thread_local! {
    static ARMED: Cell<bool> = const { Cell::new(false) };
}

/// Demande un passage au fil principal.
pub(super) fn sweep_later() {
    if ARMED.replace(true) {
        return;
    }
    let when = DispatchTime::NOW.time(LINGER.as_nanos() as i64);
    if DispatchQueue::main().after(when, sweep).is_err() {
        ARMED.set(false);
    }
}

fn sweep() {
    ARMED.set(false);
    sync::quiet_transaction();
    if with_host(|host| host.sweep()).unwrap_or(false) {
        sweep_later();
    }
}
