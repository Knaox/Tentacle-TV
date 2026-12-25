//! L'ALLOCATEUR du code Rust du bureau (session `memoire`, vague 3 ; repris tel quel pour GPUI) :
//! mimalloc, et sa purge.
//!
//! - `#[global_allocator]` : nos objets ne partagent plus les pages de l'allocateur du système avec le
//!   cache de mpv (FFmpeg alloue par `malloc`) — mesuré : au repos après une lecture interrompue, la
//!   zone du système garde 29 Mo libres au lieu de 136 (rapport de `memoire`, § 2).
//! - mimalloc ne rend qu'à une PURGE : `reclaim` toutes les quatre secondes (la période du « reclaimer »
//!   de PartitionAlloc dans CEF), et `reclaim_now` à la destruction d'un cœur de mpv
//!   (`player_core_gone`, qui rend aussi le code de la chaîne de lecture au passage suivant).
//! - Essayé puis RETIRÉ : mimalloc en zone par défaut de TOUT le processus (fonction `override`, comme
//!   PartitionAlloc dans CEF). Il tient sous macOS 26, mais coûte +60 à +80 Mo EN lecture (mpv crée et
//!   détruit des dizaines de fils, chacun garde ses pages) sans rien gagner au repos (rapport, § 3).

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use crate::code_watch::CodeWatch;

// I-7 : les grands blocs (`BIG` : images décodées, leurs fantômes) au système, le reste à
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
/// ses shaders compilés), puis un passage sur 75 (toutes les cinq minutes) — et dès qu'il a REGROSSI
/// (`CodeWatch`) : une page visitée, un défilement en font revenir 10 à 20 Mo.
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

/// Le ramassage d'un fil de fond (celui de la purge, ceux de travail) : ENTIER. Sans forcer, mimalloc 3 ne regarde
/// qu'une partie de ses arènes par passage, et saute les pages pleines. Une bibliothèque de 2 480 films défilée, deux
/// passages : 178 → 158 Mo ; quittée : 185 → 160. `TENTACLE_RECLAIM=soft` : le témoin d'une mesure.
fn sweep() {
    static SOFT: OnceLock<bool> = OnceLock::new();
    if *SOFT.get_or_init(|| std::env::var_os("TENTACLE_RECLAIM").is_some_and(|value| value == "soft")) {
        reclaim();
    } else {
        reclaim_now();
    }
}

/// Un cœur de mpv vient de partir : le code de la chaîne de lecture (mpv, FFmpeg, libplacebo) ne
/// sert plus — à rendre au prochain passage du fil de purge, sans attendre cinq minutes.
static CODE_DUE: AtomicBool = AtomicBool::new(false);

/// La fin d'un cœur de mpv (une lecture quittée, le lecteur d'aperçu au repos) : son cache rendu
/// tout de suite, puis le code de sa chaîne (Linux : +76 Mo résidents mesurés après une lecture).
pub fn player_core_gone() {
    reclaim_now();
    CODE_DUE.store(true, Ordering::Relaxed);
}

/// L'exécuteur d'arrière-plan de GPUI (ses fils « Worker-N »), posé à l'ouverture de l'app.
static WORKERS: OnceLock<gpui::BackgroundExecutor> = OnceLock::new();
/// Les fils de travail ramassent leurs pages un passage sur cinq (toutes les vingt secondes).
const WORKERS_EVERY: u32 = 5;
/// Les tâches remises à l'environnement du moteur (deux fils) : chacun en prend au moins une.
const ENGINE_TASKS: usize = 4;

/// Les fils du groupe `blocking` (smol : lecture et décodage des images), au plus.
///
/// `blocking` 1.7 ne termine plus un fil inactif tant que le groupe est SOUS sa limite (500
/// d'office) : il ne fait que grandir, jusqu'au pic de tâches simultanées. Mesuré (accueil,
/// quatre pages visitées) : 14 fils de plus, vivants pour toujours, chacun avec sa pile (0,6 Mo
/// touchés) et les pages de son tas. Huit suffisent : deux décodages à la fois (`loader.rs`), des
/// lectures et des écritures de quelques millisecondes.
const BLOCKING_THREADS: usize = 8;

/// À appeler AVANT tout autre fil : la limite du groupe `blocking`, lue à sa première tâche.
/// Une valeur déjà posée par l'utilisateur est gardée. Mesurée sous Linux (03/12) puis sous macOS
/// (05/12, M-10 : accueil après quatre pages, 51 fils → 25, ~5 Mo de tas en moins, les images chargées
/// de même) ; Windows prend la même borne SANS mesure (la crate et ses fils y sont les mêmes).
pub fn bound_blocking_threads() {
    const LIMIT: &str = "BLOCKING_MAX_THREADS";
    if std::env::var_os(LIMIT).is_none() {
        // SAFETY : le processus n'a encore qu'un fil (premier geste de `main`).
        unsafe { std::env::set_var(LIMIT, BLOCKING_THREADS.to_string()) };
    }
}

/// Les fils de travail de GPUI rendront eux aussi leurs pages libres (`collect_workers`).
pub fn watch_workers(executor: gpui::BackgroundExecutor) {
    let _ = WORKERS.set(executor);
}

/// Chaque fil de travail ramasse SES pages. mimalloc 3 ne collecte que le tas du fil qui appelle
/// (`mi_collect` : « cannot really collect process wide ») ; un bloc libéré par un AUTRE fil que
/// le sien attend, dans sa page, que son fil repasse dans l'allocateur (tous les dix mille
/// appels). Or les fils de travail (GPUI, le moteur, le groupe `blocking`) allouent ce que le fil
/// de l'interface libère, puis DORMENT : leurs pages vides restaient engagées — mesuré (accueil,
/// quatre pages visitées, cent secondes au calme) : l'arène à 61 Mo, pour 25 au repos.
/// Chaque tâche tient son fil deux millisecondes : les autres fils prennent les suivantes.
fn collect_workers() {
    fn collect_here() {
        sweep();
        std::thread::sleep(Duration::from_millis(2));
    }
    if let Some(workers) = WORKERS.get() {
        for _ in 0..workers.num_cpus() * 2 {
            workers.spawn(async { collect_here() }).detach();
        }
    }
    if let Some(engine) = tentacle_gpui_kit::runtime::handle() {
        for _ in 0..ENGINE_TASKS {
            engine.spawn(async { collect_here() });
        }
    }
    tentacle_gpui_kit::runtime::collect_on_blocking_threads(BLOCKING_THREADS * 2, sweep);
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
        let mut watch = CodeWatch::default();
        let mut drawn = 0;
        // `TENTACLE_WORKERS_COLLECT=off` : les fils de travail gardent leurs pages (témoin de mesure).
        let workers = std::env::var_os("TENTACLE_WORKERS_COLLECT").is_none_or(|value| value != "off");
        loop {
            std::thread::sleep(RECLAIM_EVERY);
            sweep();
            pass = pass.wrapping_add(1);
            if workers && pass.is_multiple_of(WORKERS_EVERY) {
                collect_workers();
            }
            let due = CODE_DUE.swap(false, Ordering::Relaxed);
            let planned = pass == CODE_FIRST_PASS || pass == CODE_SETTLED_PASS || pass.is_multiple_of(CODE_EVERY);
            let frames = tentacle_gpui_kit::runtime::frames_drawn() - drawn;
            drawn += frames;
            if watch.pass(due || planned, crate::code_pages::resident_files(), frames) {
                crate::code_pages::release();
            }
        }
    });
}
