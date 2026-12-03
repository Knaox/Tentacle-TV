//! L'environnement tokio du bureau : celui du MOTEUR (reqwest, minuteries), créé par la coquille
//! et ENTRÉ sur le fil de l'interface. Le kit n'y lance que le chargement des images.
use std::sync::OnceLock;

use tokio::runtime::Handle;

static HANDLE: OnceLock<Handle> = OnceLock::new();

/// Posé une fois par la coquille, avant la première fenêtre.
pub fn set_handle(handle: Handle) {
    let _ = HANDLE.set(handle);
}

/// `None` hors de l'app (un essai sans moteur) : rien ne se charge.
pub fn handle() -> Option<&'static Handle> {
    HANDLE.get()
}

static RECLAIM: OnceLock<fn()> = OnceLock::new();

/// La purge immédiate de l'allocateur de l'app (`mi_collect(true)`), posée une fois par le binaire.
pub fn set_reclaim(reclaim: fn()) {
    let _ = RECLAIM.set(reclaim);
}

/// Rend au système ce que l'app vient de libérer (après une éviction d'images) ; rien sans purge posée.
pub fn reclaim() {
    if let Some(reclaim) = RECLAIM.get() {
        reclaim();
    }
}

/// Les fils du groupe `blocking` (smol : lecture et décodage des images) rendent leurs pages libres
/// (`collect` : la collecte de l'allocateur de l'app, pour le fil qui l'appelle). Ils allouent ce que
/// le fil de l'interface libère, puis attendent : l'allocateur ne ramasse un tas que depuis SON fil.
/// Une tâche APRÈS l'autre — deux à la fois feraient naître un fil de plus —, et chaque réveil
/// prend le fil qui attend depuis le plus longtemps.
pub fn collect_on_blocking_threads(rounds: usize, collect: fn()) {
    smol::spawn(async move {
        for _ in 0..rounds {
            smol::unblock(collect).await;
        }
    })
    .detach();
}
