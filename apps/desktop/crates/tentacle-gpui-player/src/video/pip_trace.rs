//! Bancs : la TRACE du mouvement du PiP (Windows) — chaque geste de fenêtre joué et ce qu'il a
//! coûté, chaque taille demandée à mpv, chaque disposition de la couche. Le banc l'arme, joue une
//! entrée ou un retour, puis la relit (`examples/player_bench/pip_win.rs`) : durée, pas présentés,
//! coût par pas, temps où l'image n'avait pas la taille de son tampon. Hors de la fonction
//! `bench`, `mark` ne fait rien et ne coûte rien.

#[cfg(feature = "bench")]
use std::sync::Mutex;
use std::time::Instant;

/// Un évènement de la trace.
#[derive(Clone, Debug)]
pub struct Mark {
    pub at: Instant,
    pub what: &'static str,
    pub detail: String,
}

#[cfg(feature = "bench")]
static TRACE: Mutex<Option<Vec<Mark>>> = Mutex::new(None);

/// Le banc commence une trace (la précédente est oubliée).
pub fn arm() {
    #[cfg(feature = "bench")]
    if let Ok(mut trace) = TRACE.lock() {
        *trace = Some(Vec::new());
    }
}

/// Le banc relit la trace et l'arrête.
pub fn take() -> Vec<Mark> {
    #[cfg(feature = "bench")]
    if let Ok(mut trace) = TRACE.lock() {
        return trace.take().unwrap_or_default();
    }
    Vec::new()
}

/// Windows : la chaîne d'échange de mpv en ce moment (son adresse COM, tenue par la surface) — le
/// banc y lit, sur un fil à lui, la taille du tampon PRÉSENTÉ (`GetDesc1`, `GetLastPresentCount`).
#[cfg(feature = "bench")]
static CHAIN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

#[cfg_attr(not(all(windows, feature = "bench")), allow(dead_code, unused_variables))]
pub(crate) fn set_chain(address: usize) {
    #[cfg(feature = "bench")]
    CHAIN.store(address, std::sync::atomic::Ordering::Relaxed);
}

/// L'adresse de la chaîne de mpv (0 : aucune).
pub fn chain() -> usize {
    #[cfg(feature = "bench")]
    return CHAIN.load(std::sync::atomic::Ordering::Relaxed);
    #[cfg(not(feature = "bench"))]
    0
}

/// Ajoute un évènement, si une trace est armée (`detail` n'est calculé qu'alors).
#[cfg_attr(not(feature = "bench"), allow(unused_variables))]
pub(crate) fn mark(what: &'static str, detail: impl FnOnce() -> String) {
    #[cfg(feature = "bench")]
    if let Ok(mut trace) = TRACE.lock()
        && let Some(marks) = trace.as_mut()
    {
        marks.push(Mark {
            at: Instant::now(),
            what,
            detail: detail(),
        });
    }
}
