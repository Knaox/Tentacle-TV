//! L'éviction du cache des images, et ses compteurs.
//!
//! Mesuré (mur de 400 affiches, 300 × 450) : une affiche coûte 540 Ko de
//! pixels au processeur ET ~700 Ko dans l'atlas de GPUI (textures de
//! 1024 × 1024, six affiches chacune) ; l'atlas ne rend une texture que
//! lorsque TOUTES ses tuiles sont parties — d'où l'éviction par ordre de
//! chargement. Les tampons libérés restent « sales » dans le tas tant qu'on
//! ne le lui demande pas : `malloc_zone_pressure_relief` après une éviction.

use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{App, RenderImage, Window};
use image::Frame;
/// Au-delà, un tampon de pixels vaut d'être rendu au système dès sa libération.
const BIG_BUFFER: usize = 256 * 1024;

use smallvec::SmallVec;

use super::pipeline::{Entry, ImagePipeline, Slot};
use super::types::{ImageStats, bytes_of};

/// Une image qui ne sert plus est oubliée après ce délai (le cache d'images
/// décodées de Chromium purge de même ses entrées inutilisées).
pub(super) const UNUSED_MAX_AGE: Duration = Duration::from_secs(30);
/// Un échec n'est oublié que si plus personne ne l'a demandé depuis ce délai : d'ici là il garde son compte
/// d'essais et son délai de réessai (`RETRY_DELAYS`).
pub(super) const FAILED_FORGET_AFTER: Duration = Duration::from_secs(5);

/// Passée depuis ce temps sans être redemandée, une image qui attend n'est plus voulue.
const PASSED_BY: Duration = Duration::from_millis(250);

impl ImagePipeline {
    /// Début d'une image dessinée : évince ce qui ne sert plus (au-delà du
    /// budget, ou depuis trop longtemps), puis ouvre un nouveau tour.
    pub fn begin_frame(&mut self, window: &mut Window, cx: &mut App) {
        self.evict(Some(window), cx);
        self.release_cpu_copies();
        self.tour += 1;
        self.owner = 0;
        if self.tour == 1 {
            self.adopt_first_screen();
        }
    }

    /// La même éviction, hors de toute image dessinée (minuteur : au repos,
    /// rien ne redessine).
    pub fn purge_stale(&mut self, cx: &mut App) {
        self.evict(None, cx);
    }

    fn evict(&mut self, mut window: Option<&mut Window>, cx: &mut App) {
        let now = Instant::now();
        // Une image en ÉCHEC qui ne sert plus est oubliée (aucun pixel à rendre) : redemandée — retour
        // sur sa page, carte qui revient à l'écran —, elle repart de zéro, comme l'`<img>` remonté du
        // web. Gardée, elle restait en échec pour toute la séance (D-48).
        // … mais pas dans l'instant : une vue qui se redessine SEULE (réveillée par l'échec lui-même) la
        // redemandait à l'image suivante, sans délai — une demande par image dessinée, jusqu'au 429 du serveur.
        let failed: Vec<u64> = self
            .entries
            .iter()
            .filter(|(key, entry)| matches!(entry.slot, Slot::Failed { .. }) && !self.keeps(**key, entry))
            .filter(|(_, entry)| now.duration_since(entry.used_at) >= FAILED_FORGET_AFTER)
            .map(|(key, _)| *key)
            .collect();
        for key in failed {
            self.entries.remove(&key);
        }
        self.give_up_waiting(now);
        // (clé, rang de chargement, octets, trop vieille)
        let mut unused: Vec<(u64, u64, usize, bool)> = self
            .entries
            .iter()
            .filter(|(key, entry)| !self.keeps(**key, entry))
            .filter_map(|(key, entry)| match &entry.slot {
                Slot::Ready(image) => Some((
                    *key,
                    entry.seq,
                    bytes_of(image),
                    now.duration_since(entry.used_at) >= UNUSED_MAX_AGE,
                )),
                _ => None,
            })
            .collect();
        let mut total: usize = unused.iter().map(|(_, _, bytes, _)| bytes).sum();
        unused.sort_by_key(|(_, seq, _, _)| *seq);
        let mut freed = 0;
        for (key, _, bytes, stale) in unused {
            if !stale && total <= self.unused_budget {
                continue;
            }
            if let Some(Entry {
                slot: Slot::Ready(image),
                ..
            }) = self.entries.remove(&key)
            {
                cx.drop_image(image, window.as_deref_mut());
                total -= bytes;
                freed += bytes;
                self.evictions += 1;
            }
        }
        if freed > 0 {
            release_freed_memory();
        }
    }

    /// Une image qui attend encore son tour et que plus personne ne montre (un grand défilement l'a passée) est
    /// abandonnée : revenue à l'écran, elle se redemande. Partie, elle va au bout — ses octets se gardent.
    fn give_up_waiting(&mut self, now: Instant) {
        let gone: Vec<u64> = (self.entries.iter())
            .filter(|(key, entry)| {
                matches!(entry.slot, Slot::Loading)
                    // Celle d'une page quittée est retenue pour un retour, mais ne vaut pas une connexion.
                    && !entry.uses.is_empty()
                    && !entry.ticket.started()
                    && !self.keeps(**key, entry)
                    && now.duration_since(entry.used_at) >= PASSED_BY
            })
            .map(|(key, _)| *key)
            .collect();
        for key in gone {
            self.entries.remove(&key);
        }
    }

    /// Rend la copie PROCESSEUR des images déjà dans l'atlas.
    ///
    /// GPUI garde chaque image deux fois : ses pixels (pour l'envoyer à
    /// l'atlas) et la tuile de l'atlas. `paint_image` ne relit les pixels
    /// qu'au PREMIER envoi ; ensuite seuls comptent l'identifiant et les
    /// dimensions. Une image peinte par `ImageBox` est donc remplacée par un
    /// « fantôme » : même identifiant, mêmes dimensions, tampon de zéros
    /// jamais touché (des pages `mmap` neuves : aucune mémoire physique). La
    /// tuile ne quitte l'atlas que par notre éviction, qui oublie aussi
    /// l'entrée : les pixels ne sont jamais redemandés au fantôme.
    fn release_cpu_copies(&mut self) {
        if !ghosts_enabled() {
            return;
        }
        let mut released = false;
        for entry in self.entries.values_mut() {
            if !entry.painted || entry.ghost {
                continue;
            }
            let Slot::Ready(image) = &entry.slot else {
                continue;
            };
            let size = image.size(0);
            let (w, h) = (size.width.0 as u32, size.height.0 as u32);
            let bytes = w as usize * h as usize * 4;
            // En dessous du seuil de `big_alloc`, des zéros coûteraient autant.
            if bytes < BIG_BUFFER {
                entry.ghost = true;
                continue;
            }
            let Some(buffer) = image::RgbaImage::from_raw(w, h, vec![0u8; bytes]) else {
                continue;
            };
            let frames: SmallVec<[Frame; 1]> = SmallVec::from_buf([Frame::new(buffer)]);
            let mut ghost = RenderImage::new(frames);
            ghost.id = image.id;
            entry.slot = Slot::Ready(Arc::new(ghost));
            entry.ghost = true;
            released = true;
        }
        if released {
            release_freed_memory();
        }
    }

    /// Images en service qui chargent encore (`pendingImages` de la
    /// transition de page).
    pub fn loading_in_service(&self) -> usize {
        self.entries
            .values()
            .filter(|entry| matches!(entry.slot, Slot::Loading) && self.in_service(entry))
            .count()
    }

    /// Mène à leur terme les fondus en cours (`finishEntrances`) : une page
    /// révélée par la transition se montre POSÉE.
    pub fn settle_fades(&mut self) {
        for entry in self.entries.values_mut() {
            if matches!(entry.slot, Slot::Ready(_)) {
                entry.fade = false;
            }
        }
    }

    pub fn stats(&self) -> ImageStats {
        let mut stats = ImageStats {
            entries: self.entries.len(),
            encoded_bytes: self.loader.encoded_bytes(),
            loads: self.loads,
            img_loads: self.img_loads,
            evictions: self.evictions,
            ..Default::default()
        };
        for (key, entry) in &self.entries {
            if let Slot::Ready(image) = &entry.slot {
                let bytes = bytes_of(image);
                stats.decoded_bytes += bytes;
                if !entry.ghost || bytes < BIG_BUFFER {
                    stats.cpu_bytes += bytes;
                }
                if self.keeps(*key, entry) {
                    stats.in_use_bytes += bytes;
                }
            }
        }
        stats
    }
}

/// `TENTACLE_IMAGE_GHOST=off` : garder la copie processeur (témoin).
/// Sans le gros allocateur, un tampon de zéros ne serait pas gratuit.
fn ghosts_enabled() -> bool {
    use std::sync::OnceLock;
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var("TENTACLE_IMAGE_GHOST").as_deref() != Ok("off"))
}

/// Rend au système les pages que le tas garde après des libérations (sans
/// cela, 400 affiches évincées laissaient 270 Mo « sales » — mesuré).
pub(super) fn release_freed_memory() {
    // L'allocateur de l'app (mimalloc) d'abord : c'est lui qui tient les pixels décodés.
    crate::runtime::reclaim();
    #[cfg(target_os = "macos")]
    {
        unsafe extern "C" {
            fn malloc_zone_pressure_relief(zone: *mut std::ffi::c_void, goal: usize) -> usize;
        }
        // SAFETY : fonction publique de libmalloc ; zone nulle = toutes les
        // zones, but 0 = tout ce qui peut être rendu.
        unsafe {
            malloc_zone_pressure_relief(std::ptr::null_mut(), 0);
        }
    }
}
