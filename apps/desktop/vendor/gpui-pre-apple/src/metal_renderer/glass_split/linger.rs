//! TENTACLE (retouche n° 1, « Mue ») — ce qui PART s'attarde. Une couche « dessus » retirée l'est à l'instant ; la
//! page qui montre la même chose n'est à l'écran qu'une ou deux trames plus tard (`present`) : la barre perdait son
//! texte, le portrait d'un profil disparaissait sur l'accueil, le temps d'un éclair. L'hôte la garde donc un instant en
//! place ; c'est ici qu'on la retire, même si l'app ne dessine plus rien.
use std::cell::Cell;
use std::time::Duration;

use dispatch2::{DispatchQueue, DispatchTime};

use super::{sync, with_host};

/// Trois trames à 120 Hz : la page a eu le temps d'arriver.
pub const LINGER: Duration = Duration::from_millis(26);

/// Entre deux passages : une trame à 120 Hz, ce qui part en fondu le fait sans marche.
const TICK: Duration = Duration::from_millis(8);

thread_local! {
    static ARMED: Cell<bool> = const { Cell::new(false) };
}

/// Demande un passage au fil principal.
pub(super) fn sweep_later() {
    if ARMED.replace(true) {
        return;
    }
    let when = DispatchTime::NOW.time(TICK.as_nanos() as i64);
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
