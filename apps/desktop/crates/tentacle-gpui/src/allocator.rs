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
/// Le code qui ne sert plus (`code_pages.rs`, Linux : le binaire et les bibliothèques) est rendu au
/// troisième passage (12 s : le lancement est fini), une minute après (la première page est posée,
/// ses shaders compilés), puis un passage sur 75 (toutes les cinq minutes).
const CODE_FIRST_PASS: u32 = 3;
const CODE_SETTLED_PASS: u32 = 18;
const CODE_EVERY: u32 = 75;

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
///
/// mimalloc 3 : `mi_collect` ne fait RIEN sur un fil qui n'a jamais alloué (son tas de fil n'existe
/// pas encore : retour immédiat, avant la purge des arènes) — or ce fil ne fait que dormir. Mesuré
/// sous Linux (03/12, accueil défilé puis 40 s au calme) : 338 Mo anonymes, que rien ne rendait ;
/// 190 avec une purge qui passe. D'où l'allocation d'entrée, gardée pour la vie du fil.
pub fn start_reclaimer() {
    let _ = std::thread::Builder::new().name("memory-reclaim".into()).spawn(|| {
        let _own_heap = std::hint::black_box(Box::new(0u8));
        let mut pass = 0u32;
        loop {
            std::thread::sleep(RECLAIM_EVERY);
            reclaim();
            pass = pass.wrapping_add(1);
            if pass == CODE_FIRST_PASS || pass == CODE_SETTLED_PASS || pass.is_multiple_of(CODE_EVERY) {
                crate::code_pages::release();
            }
        }
    });
}
