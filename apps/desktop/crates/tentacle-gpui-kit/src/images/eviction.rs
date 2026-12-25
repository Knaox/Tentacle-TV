//! L'éviction du cache des images, et ses compteurs.
//!
//! Mesuré (mur de 400 affiches, 300 × 450) : une affiche coûte 540 Ko de
//! pixels au processeur ET ~700 Ko dans l'atlas de GPUI (textures de
//! 1024 × 1024, six affiches chacune) ; l'atlas ne rend une texture que
//! lorsque TOUTES ses tuiles sont parties — d'où l'éviction par ordre de
//! chargement. Les tampons libérés restent « sales » dans le tas tant qu'on
//! ne le lui demande pas : `malloc_zone_pressure_relief` après une éviction.

use std::time::{Duration, Instant};

use gpui::{App, Window};

use super::ghost::{self, BIG_BUFFER};
use super::pipeline::{Entry, ImagePipeline, Slot};
use super::types::{ImageStats, bytes_of};

/// Une image qui ne sert plus est oubliée après ce délai (le cache d'images
/// décodées de Chromium purge de même ses entrées inutilisées).
pub(super) const UNUSED_MAX_AGE: Duration = Duration::from_secs(30);
/// Préparée d'avance (`warm` : le décor d'une carte survolée) et demandée par personne : écrite sur le disque, elle n'a
/// rien à faire en mémoire vive au-delà du clic qu'elle attendait — un fond en 1080p y pèse 8 Mo. Le temps de lire ce
/// que dit la carte avant d'y cliquer.
const PREPARED_MAX_AGE: Duration = Duration::from_secs(10);
/// Un échec n'est oublié que si plus personne ne l'a demandé depuis ce délai : d'ici là il garde son compte
/// d'essais et son délai de réessai (`RETRY_DELAYS`).
pub(super) const FAILED_FORGET_AFTER: Duration = Duration::from_secs(5);

/// Passée depuis ce temps sans être redemandée, une image qui attend n'est plus voulue.
const PASSED_BY: Duration = Duration::from_millis(250);

/// Une image décodée que plus personne ne montre.
#[derive(Clone, Copy)]
struct Unused {
    key: u64,
    /// Son rang de chargement : les voisines partagent une texture d'atlas, rendue quand elle est vide.
    loaded: u64,
    bytes: usize,
    idle: Duration,
    /// Personne ne l'a encore demandée.
    prepared: bool,
}

/// CE QUI PART : tout ce qui n'a pas servi depuis `UNUSED_MAX_AGE` (`PREPARED_MAX_AGE` si personne ne l'a demandé), puis
/// les plus anciennes chargées, jusqu'à ce que le reste tienne dans `budget`. Une image en service n'arrive jamais ici :
/// ce que le défilement laisse derrière lui tient donc dans ce budget, quelle que soit la longueur de la page. PUR.
fn to_let_go(mut unused: Vec<Unused>, budget: usize) -> Vec<u64> {
    unused.sort_unstable_by_key(|image| image.loaded);
    let mut left: usize = unused.iter().map(|image| image.bytes).sum();
    let mut gone = Vec::new();
    for image in unused {
        let most = if image.prepared {
            PREPARED_MAX_AGE
        } else {
            UNUSED_MAX_AGE
        };
        if image.idle >= most || left > budget {
            left -= image.bytes;
            gone.push(image.key);
        }
    }
    gone
}

impl ImagePipeline {
    /// Début d'une image dessinée : évince ce qui ne sert plus (au-delà du
    /// budget, ou depuis trop longtemps), puis ouvre un nouveau tour.
    pub fn begin_frame(&mut self, window: &mut Window, cx: &mut App) {
        self.evict(Some(window), cx);
        self.release_cpu_copies(cx);
        self.tour += 1;
        self.owner = 0;
        if self.tour == 1 {
            self.adopt_first_screen();
        }
    }

    /// La même éviction, hors de toute image dessinée (minuteur : au repos,
    /// rien ne redessine). C'est aussi là que le tas du fil de l'interface se ramasse, s'il a rendu des images depuis :
    /// pas à chaque éviction, un défilement en fait une par rangée.
    pub fn purge_stale(&mut self, cx: &mut App) {
        self.evict(None, cx);
        if std::mem::take(&mut self.freed) {
            release_freed_memory();
        }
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
        let unused: Vec<Unused> = (self.entries.iter())
            .filter(|(key, entry)| !self.keeps(**key, entry))
            .filter_map(|(key, entry)| match &entry.slot {
                Slot::Ready(image) => Some(Unused {
                    key: *key,
                    loaded: entry.seq,
                    bytes: bytes_of(image),
                    idle: now.duration_since(entry.used_at),
                    prepared: entry.uses.is_empty(),
                }),
                _ => None,
            })
            .collect();
        for key in to_let_go(unused, self.unused_budget) {
            if let Some(Entry {
                slot: Slot::Ready(image),
                ..
            }) = self.entries.remove(&key)
            {
                cx.drop_image(image, window.as_deref_mut());
                self.evictions += 1;
                self.freed = true;
            }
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

    /// Rend la copie PROCESSEUR des images déjà dans l'atlas (`ghost.rs`). Une image peinte par `ImageBox` devient un
    /// fantôme : sa tuile ne quitte l'atlas que par notre éviction, qui oublie aussi l'entrée.
    fn release_cpu_copies(&mut self, cx: &App) {
        let mut released = Vec::new();
        for entry in self.entries.values_mut() {
            if !entry.painted || entry.ghost {
                continue;
            }
            let Slot::Ready(image) = &mut entry.slot else {
                continue;
            };
            entry.ghost = true;
            if let Some(ghost) = ghost::of(image) {
                released.push(std::mem::replace(image, ghost));
            }
        }
        ghost::let_go(released, cx);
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

#[cfg(test)]
mod tests {
    use super::*;

    const MB: usize = 1024 * 1024;

    fn image(rank: u64, bytes: usize, idle: u64) -> Unused {
        Unused {
            key: 100 + rank,
            loaded: rank,
            bytes,
            idle: Duration::from_secs(idle),
            prepared: false,
        }
    }

    #[test]
    fn a_long_scroll_leaves_a_bounded_trail() {
        // Mille affiches défilées en une minute, une à une : jamais plus que le budget derrière soi.
        let mut trail: Vec<Unused> = Vec::new();
        for rank in 0..1000 {
            trail.push(image(rank, MB / 2, 0));
            let gone = to_let_go(trail.clone(), 8 * MB);
            trail.retain(|one| !gone.contains(&one.key));
            assert!(
                trail.iter().map(|one| one.bytes).sum::<usize>() <= 8 * MB,
                "affiche {rank}"
            );
        }
        // Ce qui reste : les dernières vues, pour un petit retour en arrière sans attente.
        assert_eq!((trail.len(), trail[0].key), (16, 100 + 984));
    }

    #[test]
    fn what_has_not_served_for_a_while_goes_even_within_the_budget() {
        let trail = vec![image(2, MB, 3), image(1, MB, 31), image(3, MB, 30)];
        assert_eq!(to_let_go(trail, 8 * MB), [101, 103]);
        // Une seule grande image, plus lourde que le budget : elle part, le reste tient.
        assert_eq!(to_let_go(vec![image(1, 20 * MB, 0), image(2, MB, 0)], 8 * MB), [101]);
        assert!(to_let_go(Vec::new(), 0).is_empty());
        // Le décor d'une carte survolée, sur laquelle on n'a pas cliqué.
        let prepared = |idle| Unused {
            prepared: true,
            ..image(1, 7 * MB, idle)
        };
        assert!(to_let_go(vec![prepared(8)], 8 * MB).is_empty());
        assert_eq!(to_let_go(vec![prepared(10)], 8 * MB), [101]);
    }
}
