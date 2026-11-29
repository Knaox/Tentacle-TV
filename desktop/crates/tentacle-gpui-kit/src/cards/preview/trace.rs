//! La TRACE de banc de l'aperçu (`TENTACLE_PREVIEW_TRACE=1`, lue seulement quand le canal de banc
//! est ouvert) : chaque évènement de la machine, son pas, la vidéo — sur la sortie d'erreur, avec
//! l'heure de la machine. Sert à MESURER le départ d'un aperçu (D-5) ; rien hors d'un banc.
use std::sync::OnceLock;

fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| crate::bench::enabled() && std::env::var_os("TENTACLE_PREVIEW_TRACE").is_some())
}

/// Une ligne de trace : `[aperçu] <ms> <carte> <ce qui arrive>`.
pub fn line(key: &str, what: impl FnOnce() -> String) {
    if on() {
        let short: String = key.chars().take(8).collect();
        eprintln!("[aperçu] {:>8.0} {short} {}", super::drive::now_ms(), what());
    }
}
