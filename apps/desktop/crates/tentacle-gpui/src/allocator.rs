//! L'ALLOCATEUR du code Rust du bureau (session `memoire`, vague 3 ; repris tel quel pour GPUI) :
//! mimalloc, et sa purge.
//!
//! - `#[global_allocator]` : nos objets ne partagent plus les pages de l'allocateur du système avec le
//!   cache de mpv (FFmpeg alloue par `malloc`) — mesuré : au repos après une lecture interrompue, la
//!   zone du système garde 29 Mo libres au lieu de 136 (rapport de `memoire`, § 2).
//! - mimalloc ne rend qu'à une PURGE : `reclaim` toutes les quatre secondes (la période du « reclaimer »
//!   de PartitionAlloc dans CEF), et `reclaim_now` à la destruction d'un cœur de mpv.
//! - Essayé puis RETIRÉ : mimalloc en zone par défaut de TOUT le processus (fonction `override`, comme
//!   PartitionAlloc dans CEF). Il tient sous macOS 26, mais coûte +60 à +80 Mo EN lecture (mpv crée et
//!   détruit des dizaines de fils, chacun garde ses pages) sans rien gagner au repos (rapport, § 3).

use std::time::Duration;

// I-7 : les grands blocs (≥ 256 Kio : images décodées, leurs fantômes) au système, le reste à
// mimalloc (`big_alloc.rs`).
#[global_allocator]
static ALLOCATOR: crate::big_alloc::BigAlloc = crate::big_alloc::BigAlloc(mimalloc::MiMalloc);

// L'API C de mimalloc, liée par `libmimalloc-sys` (la dépendance de `mimalloc`).
unsafe extern "C" {
    fn mi_collect(force: bool);
}

/// La période de la purge (celle du « reclaimer » de PartitionAlloc).
const RECLAIM_EVERY: Duration = Duration::from_secs(4);

/// Rend au système les pages libres dont le délai de purge est passé (quelques microsecondes
/// quand il n'y a rien à rendre).
pub fn reclaim() {
    // SAFETY : fonction de mimalloc, sûre depuis n'importe quel fil.
    unsafe { mi_collect(false) };
}

/// Rend TOUT DE SUITE les pages libres (fin d'une lecture : le cache de mpv vient de partir).
pub fn reclaim_now() {
    // SAFETY : idem.
    unsafe { mi_collect(true) };
}

/// La purge périodique, sur un fil à elle (dort entre deux passages).
pub fn start_reclaimer() {
    let _ = std::thread::Builder::new().name("memory-reclaim".into()).spawn(|| {
        loop {
            std::thread::sleep(RECLAIM_EVERY);
            reclaim();
        }
    });
}
