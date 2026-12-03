//! Ce que l'APP prête au lecteur (posé une fois par le binaire, avant le premier lecteur) : la garde
//! des variables de banc (une version livrée ne les lit jamais) et la purge de l'allocateur (le
//! cache de mpv, libéré à sa destruction, est rendu au système tout de suite), le dossier de cache
//! du profil. Sans rien de posé : aucune variable de banc lue, aucune purge, aucun cache de shaders.

use std::ffi::OsString;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

static BENCH_ALLOWED: AtomicBool = AtomicBool::new(false);
static FORCE_SILENT: AtomicBool = AtomicBool::new(false);
static BACKGROUND: AtomicBool = AtomicBool::new(false);
static RECLAIM: OnceLock<fn()> = OnceLock::new();
static SHADER_CACHE: OnceLock<String> = OnceLock::new();

/// L'app dit si ce binaire est un banc (`release::bench_allowed()` du socle).
pub fn allow_bench(allowed: bool) {
    BENCH_ALLOWED.store(allowed, Ordering::Relaxed);
}

/// Une variable d'environnement de BANC ; rien dans une version livrée.
pub fn bench_var(name: &str) -> Option<OsString> {
    BENCH_ALLOWED
        .load(Ordering::Relaxed)
        .then(|| std::env::var_os(name))
        .flatten()
}

/// Banc muet : aucune sortie son (`ao=null`), sourdine forcée, quoi qu'on demande ensuite.
pub fn force_silent(silent: bool) {
    FORCE_SILENT.store(silent, Ordering::Relaxed);
}

/// Le lecteur est-il muet (banc) ? `force_silent`, le canal de banc du socle, ou `TENTACLE_MUTE=1`.
pub fn silent() -> bool {
    // Un banc du socle (son canal ouvert) est TOUJOURS muet, sans rien demander à personne.
    FORCE_SILENT.load(Ordering::Relaxed)
        || tentacle_gpui_kit::bench::enabled()
        || bench_var("TENTACLE_MUTE").is_some_and(|v| v == "1")
}

/// Banc en arrière-plan : aucune fenêtre du lecteur (le PiP) ne passe devant.
pub fn set_background(background: bool) {
    BACKGROUND.store(background, Ordering::Relaxed);
}

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub(crate) fn background() -> bool {
    BACKGROUND.load(Ordering::Relaxed) || tentacle_gpui_kit::bench::enabled()
}

/// Ce lancement est-il un banc en ARRIÈRE-PLAN (hors banc du verre, dont la fenêtre reste à l'écran) ?
#[cfg(target_os = "macos")]
pub(crate) fn background_bench() -> bool {
    BACKGROUND.load(Ordering::Relaxed) && bench_var("TENTACLE_BEHIND").is_none_or(|v| v != "1")
}

/// Le dossier de CACHE du profil (`<données>/cache`), posé une fois par le binaire : le lecteur y
/// range les shaders compilés de mpv (`mpv-shaders/`), d'une lecture à l'autre. Sans lui (un
/// banc) : aucun cache de shaders, comme avant.
pub fn set_cache_dir(dir: &std::path::Path) {
    if let Some(dir) = dir.join("mpv-shaders").to_str() {
        let _ = SHADER_CACHE.set(dir.to_owned());
    }
}

pub(crate) fn shader_cache_dir() -> Option<&'static str> {
    SHADER_CACHE.get().map(String::as_str)
}

/// La purge immédiate de l'allocateur de l'app (`mi_collect(true)`), posée une fois.
pub fn set_reclaim(reclaim: fn()) {
    let _ = RECLAIM.set(reclaim);
}

pub(crate) fn reclaim_now() {
    if let Some(reclaim) = RECLAIM.get() {
        reclaim();
    }
}
