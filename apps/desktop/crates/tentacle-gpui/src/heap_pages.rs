//! CE QUE LE TAS GARDE POUR RIEN — les pages de mimalloc, par taille de bloc : ce qui y vit, ce qu'elles occupent en
//! mémoire physique (Linux, binaire de banc : `heap_trace.rs` l'écrit à côté de son relevé). Un bloc oublié dans une
//! page de 512 Kio la retient entière : c'est là que passe la moitié d'un tas de vingt-six fils.
use std::collections::BTreeMap;
use std::ffi::c_void;
use std::fmt::Write as _;

/// `mi_heap_area_t` (mimalloc 3, `mimalloc.h`).
#[repr(C)]
struct Area {
    blocks: *mut c_void,
    reserved: usize,
    committed: usize,
    used: usize,
    block_size: usize,
    full_block_size: usize,
    internal: *mut c_void,
}

type Visitor = extern "C" fn(*const c_void, *const Area, *mut c_void, usize, *mut c_void) -> bool;

unsafe extern "C" {
    fn mi_heap_visit_blocks(heap: *mut c_void, blocks: bool, visitor: Visitor, arg: *mut c_void) -> bool;
}

struct Page {
    at: usize,
    length: usize,
    used: usize,
    block: usize,
}

extern "C" fn note(_: *const c_void, area: *const Area, _: *mut c_void, _: usize, into: *mut c_void) -> bool {
    // SAFETY : mimalloc passe une description valide, et `into` est le vecteur de `table`.
    let (area, pages) = unsafe { (&*area, &mut *into.cast::<Vec<Page>>()) };
    // La place est réservée d'avance : rien ne s'alloue pendant la visite.
    if pages.len() == pages.capacity() {
        return false;
    }
    pages.push(Page {
        at: area.blocks as usize,
        length: area.reserved,
        used: area.used * area.block_size,
        block: area.block_size,
    });
    true
}

/// Les octets de `[at, at + length]` en mémoire physique.
fn resident(at: usize, length: usize) -> usize {
    const PAGE: usize = 4096;
    let from = at & !(PAGE - 1);
    let count = (at + length - from).div_ceil(PAGE);
    let mut map = vec![0_u8; count];
    // SAFETY : une plage que mimalloc tient ; `map` a un octet par page.
    if unsafe { libc::mincore(from as *mut c_void, count * PAGE, map.as_mut_ptr()) } != 0 {
        return 0;
    }
    map.iter().filter(|page| **page & 1 == 1).count() * PAGE
}

/// Une ligne par taille de bloc : `taille pages vivant résident` (octets). Les autres fils tournent : à quelques blocs près.
pub fn table() -> String {
    let mut pages: Vec<Page> = Vec::with_capacity(200_000);
    // SAFETY : le tas principal ; la visite ne lit que les en-têtes de pages.
    unsafe { mi_heap_visit_blocks(std::ptr::null_mut(), false, note, (&raw mut pages).cast()) };
    let mut sizes: BTreeMap<usize, (usize, usize, usize)> = BTreeMap::new();
    for page in &pages {
        let sum = sizes.entry(page.block).or_default();
        *sum = (sum.0 + 1, sum.1 + page.used, sum.2 + resident(page.at, page.length));
    }
    let mut text = String::new();
    for (block, (count, used, resident)) in sizes {
        let _ = writeln!(text, "{block} {count} {used} {resident}");
    }
    text
}
