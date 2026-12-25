//! QUI TIENT LE TAS — un relevé des blocs VIVANTS du code Rust, par pile d'appels (Linux, binaire de banc seulement :
//! fonction `bench`). Ni `heaptrack` ni `bpftrace` sur le poste : notre allocateur sait tout ce qu'il donne.
//!
//! `TENTACLE_HEAP_TRACE=<dossier>` l'allume ; un fichier `<dossier>/ask` posé là fait écrire `<dossier>/heap-<n>.txt`
//! (blocs vivants, octets, pile) et `pages-<n>.txt` (`heap_pages.rs`), que `apps/desktop/bench/heap_trace.py` nomme et
//! regroupe. Tout grand bloc est suivi ;
//! les petits par sondage, un tous les `EVERY` octets alloués : leur poids est rendu à l'échelle.
use std::cell::Cell;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering};
use std::sync::{LazyLock, Mutex};
use std::time::Duration;

/// Un petit bloc sondé tous les tant d'octets.
const EVERY: usize = 64 * 1024;
const DEPTH: usize = 48;
/// Un compteur par tranche d'adresses : une libération sur mille prend le verrou, pas toutes.
const SLOTS: usize = 1 << 20;

type Stack = Box<[usize]>;

struct Block {
    /// Ce qu'il représente (`EVERY` au moins pour un petit bloc sondé).
    weight: usize,
    size: usize,
    stack: Stack,
}

static ON: AtomicBool = AtomicBool::new(false);
static LIVE: LazyLock<Mutex<HashMap<usize, Block>>> = LazyLock::new(Mutex::default);
static SEEN: [AtomicU8; SLOTS] = [const { AtomicU8::new(0) }; SLOTS];

thread_local! {
    /// Ce qu'on alloue pour tenir le relevé n'y entre pas.
    static INSIDE: Cell<bool> = const { Cell::new(false) };
    static LEFT: Cell<usize> = const { Cell::new(EVERY) };
}

fn slot(at: usize) -> &'static AtomicU8 {
    &SEEN[(at >> 4).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> (64 - 20)]
}

/// À partir de quelle taille un bloc va droit au système : `usual`, ou `TENTACLE_BIG_KB`. Lu à la première allocation,
/// le même jusqu'au bout : un bloc se rend là où il a été pris.
#[inline]
pub fn from(usual: usize) -> usize {
    static FROM: AtomicUsize = AtomicUsize::new(0);
    match FROM.load(Ordering::Relaxed) {
        0 => {
            // SAFETY : `getenv` et `atoi` n'allouent rien ; le processus n'a encore qu'un fil.
            let asked = unsafe {
                let text = libc::getenv(c"TENTACLE_BIG_KB".as_ptr());
                if text.is_null() { 0 } else { libc::atoi(text) }
            };
            let from = if asked >= 8 { asked as usize * 1024 } else { usual };
            FROM.store(from, Ordering::Relaxed);
            from
        }
        known => known,
    }
}

/// Hors du relevé lui-même, et d'un fil qui finit.
fn outside(run: impl FnOnce()) {
    let entered = INSIDE.try_with(|inside| !inside.replace(true));
    if entered == Ok(true) {
        run();
        let _ = INSIDE.try_with(|inside| inside.set(false));
    }
}

/// Un bloc vient de naître.
#[inline]
pub fn born(at: *mut u8, size: usize) {
    if at.is_null() || !ON.load(Ordering::Relaxed) {
        return;
    }
    let weight = if size >= EVERY {
        size
    } else {
        let due = LEFT.try_with(|left| match left.get().checked_sub(size) {
            Some(rest) if rest > 0 => {
                left.set(rest);
                false
            }
            _ => {
                left.set(EVERY);
                true
            }
        });
        if due != Ok(true) {
            return;
        }
        EVERY
    };
    outside(|| note(at as usize, size, weight));
}

#[cold]
fn note(at: usize, size: usize, weight: usize) {
    let mut frames = [std::ptr::null_mut(); DEPTH];
    // SAFETY : le tampon a `DEPTH` places.
    let found = unsafe { libc::backtrace(frames.as_mut_ptr(), DEPTH as i32) }.max(0) as usize;
    let stack = frames[..found].iter().map(|frame| *frame as usize).collect();
    let Ok(mut live) = LIVE.lock() else { return };
    if live.insert(at, Block { weight, size, stack }).is_none() {
        let _ = slot(at).try_update(Ordering::Relaxed, Ordering::Relaxed, |count| {
            Some(count.saturating_add(1))
        });
    }
}

/// Un bloc s'en va.
#[inline]
pub fn gone(at: *mut u8) {
    if ON.load(Ordering::Relaxed) && slot(at as usize).load(Ordering::Relaxed) > 0 {
        outside(|| forget(at as usize));
    }
}

#[cold]
fn forget(at: usize) {
    let Ok(mut live) = LIVE.lock() else { return };
    if live.remove(&at).is_some() {
        // Saturé, un compteur ne redescend plus : au pire, un verrou de trop.
        let _ = slot(at).try_update(Ordering::Relaxed, Ordering::Relaxed, |count| {
            (count < u8::MAX).then(|| count.saturating_sub(1))
        });
    }
}

/// À appeler tôt dans `main`.
pub fn start() {
    let Some(dir) = std::env::var_os("TENTACLE_HEAP_TRACE").map(PathBuf::from) else {
        return;
    };
    LazyLock::force(&LIVE);
    ON.store(true, Ordering::Relaxed);
    let watch = move || {
        INSIDE.with(|inside| inside.set(true));
        let mut rank = 0;
        loop {
            std::thread::sleep(Duration::from_millis(300));
            if std::fs::remove_file(dir.join("ask")).is_ok() {
                rank += 1;
                write(&dir, rank);
            }
        }
    };
    let _ = std::thread::Builder::new().name("heap-trace".into()).spawn(watch);
}

fn write(dir: &Path, rank: usize) {
    let mut by_stack: HashMap<&[usize], (usize, usize, usize)> = HashMap::new();
    let Ok(live) = LIVE.lock() else { return };
    for block in live.values() {
        let sum = by_stack.entry(&block.stack).or_default();
        *sum = (sum.0 + block.weight, sum.1 + 1, sum.2.max(block.size));
    }
    let mut text = String::new();
    for (stack, (bytes, blocks, largest)) in &by_stack {
        let _ = write!(text, "{bytes} {blocks} {largest}");
        for frame in *stack {
            let _ = write!(text, " {frame:x}");
        }
        text.push('\n');
    }
    drop(live);
    // Où chaque fichier est posé : de quoi nommer les adresses.
    let maps = std::fs::read_to_string("/proc/self/maps").unwrap_or_default();
    let _ = std::fs::write(dir.join(format!("pages-{rank}.txt")), crate::heap_pages::table());
    let _ = std::fs::write(dir.join(format!("maps-{rank}.txt")), maps);
    let partial = dir.join("heap.part");
    if std::fs::write(&partial, text).is_ok() {
        let _ = std::fs::rename(partial, dir.join(format!("heap-{rank}.txt")));
    }
}
