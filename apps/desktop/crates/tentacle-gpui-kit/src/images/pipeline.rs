//! Le cache des images DÉCODÉES — le premier poste de mémoire d'une page
//! d'affiches. Branché à la racine : tout `img(…)` de l'application passe par lui.
//!
//! Le choix (mesuré au rapport) :
//! - une image EN SERVICE (redemandée pendant la dernière image dessinée :
//!   à l'écran ou à son approche) n'est jamais évincée ;
//! - celles qui ne servent plus (page quittée, carte défilée loin de l'écran)
//!   restent pour un retour rapide, au plus `TENTACLE_PROTO_IMAGE_CACHE_MB`
//!   (8 Mo de pixels) et au plus 30 s — puis sont libérées, par ordre de
//!   chargement : mémoire du processeur ET tuile de l'atlas (`eviction.rs`) ;
//! - GPUI, sans ce cache, garde chaque image décodée pour toujours. Le « tour »
//!   avance à chaque image dessinée (`begin_frame`, appelé par la racine avant
//!   toute page) : chaque image montée repasse par `load`.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{App, Context, EntityId, ImageCache, ImageCacheError, RenderImage, Resource, Task, WeakEntity, Window};
use smallvec::SmallVec;

use super::loader::Loader;
use super::slots::Ticket;
pub use super::types::{ImageStats, ImageStatus};
use super::types::{bytes_of, key_of};

/// Délais avant nouvelle tentative (`CardImage.tsx`, `RETRY_DELAYS_MS`), puis 30 s : un serveur un
/// instant injoignable, un jeton qui vient de changer, un 429 ne laissent pas un aplat pour la séance.
const RETRY_DELAYS: [Duration; 3] = [Duration::from_secs(2), Duration::from_secs(8), Duration::from_secs(30)];
/// Ensuite, tant que l'image SERT (une page d'Octave gardée vivante) : un essai par minute (D-48). Le
/// web abandonne, mais une page remontée y recrée l'`<img>` et le navigateur redemande.
const LATE_RETRY: Duration = Duration::from_secs(60);

pub(super) enum Slot {
    Loading,
    Ready(Arc<RenderImage>),
    /// `wake` : un réveil est déjà programmé pour la prochaine tentative. `settled` : un corps que le
    /// décodeur ne sait pas lire (`diagnose::Unsupported`) — plus de tentative tant qu'elle sert.
    Failed {
        at: Instant,
        wake: bool,
        settled: bool,
    },
}

pub(super) struct Entry {
    pub(super) slot: Slot,
    /// Qui s'en sert : (hôte de page, tour de son dernier rendu où elle a
    /// été demandée) — plusieurs pendant une transition. Hôte 0 : hors page.
    pub(super) uses: SmallVec<[(u64, u64); 2]>,
    /// Dernière demande (l'âge d'une image qui ne sert plus).
    pub(super) used_at: Instant,
    /// Rang de chargement : l'éviction suit cet ordre (les voisines de
    /// chargement partagent une texture d'atlas, rendue quand elle est vide).
    pub(super) seq: u64,
    /// Fin du chargement — départ du fondu.
    pub(super) loaded_at: Option<Instant>,
    /// Faut-il un fondu ? Non si l'image a déjà été montrée dans la séance.
    pub(super) fade: bool,
    /// Peinte au moins une fois avec ses vrais pixels (donc dans l'atlas).
    pub(super) painted: bool,
    /// Sa copie processeur a été rendue (`eviction.rs`, « fantôme »).
    pub(super) ghost: bool,
    /// Échecs déjà subis (les nouvelles tentatives en dépendent).
    pub(super) failures: usize,
    /// (hôte, tour) de sa dernière demande par une boîte À L'ÉCRAN (`owners.rs`).
    pub(super) shown: Option<(u64, u64)>,
    /// Les vues qui l'attendent : toutes se redessinent quand elle est prête — pas la première seulement
    /// (la même image demandée par deux vues, ou préparée d'avance par `warm`).
    pub(super) waiting: SmallVec<[EntityId; 1]>,
    /// Son rang dans l'attente d'une connexion : à l'écran, à l'approche (`slots.rs`).
    pub(super) ticket: Arc<Ticket>,
    /// Son chargement : l'entrée oubliée, il est annulé.
    pub(super) task: Option<Task<()>>,
}

pub struct ImagePipeline {
    pub(super) this: WeakEntity<Self>,
    pub(super) loader: Arc<Loader>,
    pub(super) entries: HashMap<u64, Entry>,
    /// Images déjà montrées pendant la séance (`lib/seenImages` du web).
    pub(super) seen: HashSet<u64>,
    pub(super) tour: u64,
    /// L'hôte de page en cours de rendu (0 : aucun), et le tour du dernier
    /// rendu de chaque hôte vivant. Une page mise en cache par GPUI ne
    /// redemande pas ses images à chaque image dessinée : elles restent en
    /// service tant que son DERNIER rendu les a demandées.
    pub(super) owner: u64,
    pub(super) owner_tours: HashMap<u64, (u64, Option<Instant>)>,
    pub(super) unused_budget: usize,
    pub(super) loads: u64,
    /// Dont les chargements demandés par un `img(…)` ou un appel direct du
    /// cache (les autres viennent d'`ImageBox`).
    pub(super) img_loads: u64,
    /// La demande en cours vient d'un `img(…)` (posé par `ImageCache::load`).
    pub(super) via_img: bool,
    /// La demande en cours vient d'une boîte HORS de l'écran (à l'approche seulement).
    pub(super) offscreen: bool,
    pub(super) evictions: u64,
    /// Des images sont parties depuis la dernière purge : le tas a de quoi rendre (`eviction.rs`).
    pub(super) freed: bool,
    /// Les images demandées depuis chaque `begin_demands` : ce qu'une vue portée tiendra en service.
    pub(super) demands: Vec<Vec<u64>>,
    /// Les images ÉPINGLÉES (la photo du compte, I-6) : jamais évincées (`pins.rs`).
    pub(super) pins: super::pins::Pins,
    /// (hôte, tour) où une boîte À L'ÉCRAN a su qu'elle demanderait son image, sans l'avoir encore fait.
    pub(super) about_to_ask: Option<(u64, u64)>,
    /// Les images du premier écran, telles qu'écrites (`first_screen.rs`).
    pub(super) first_screen: Vec<u64>,
}

impl ImagePipeline {
    pub fn new(unused_budget: usize, encoded_budget: usize, cx: &mut Context<Self>) -> Self {
        Self {
            this: cx.weak_entity(),
            loader: Arc::new(Loader::new(encoded_budget)),
            entries: HashMap::new(),
            seen: HashSet::new(),
            tour: 0,
            owner: 0,
            owner_tours: HashMap::new(),
            unused_budget,
            loads: 0,
            img_loads: 0,
            via_img: false,
            offscreen: false,
            evictions: 0,
            freed: false,
            demands: Vec::new(),
            pins: Default::default(),
            about_to_ask: None,
            first_screen: Vec::new(),
        }
    }

    pub fn status(&self, uri: &str) -> ImageStatus {
        let Some(entry) = self.entries.get(&key_of(uri)) else {
            return ImageStatus::Unknown;
        };
        match (&entry.slot, entry.loaded_at) {
            (Slot::Ready(_), Some(since)) => ImageStatus::Ready {
                since,
                fade: entry.fade,
            },
            // La REPRISE d'une image en échec se dessine encore en échec, jusqu'à ce qu'elle aboutisse : passer
            // de l'aplat d'échec à celui d'attente à chaque essai faisait clignoter une adresse cassée (retour de
            // Damien du 05/12, vignettes d'épisodes).
            (Slot::Loading, _) if entry.failures > 0 => ImageStatus::Failed,
            (Slot::Ready(_), None) | (Slot::Loading, _) => ImageStatus::Loading,
            (Slot::Failed { .. }, _) => ImageStatus::Failed,
        }
    }

    /// Délai restant avant la prochaine tentative d'un échec (`None` : pas d'échec, ou définitif).
    fn retry_wait(&self, key: u64) -> Option<Duration> {
        let entry = self.entries.get(&key)?;
        let Slot::Failed { at, settled: false, .. } = entry.slot else {
            return None;
        };
        let delay = RETRY_DELAYS
            .get(entry.failures.saturating_sub(1))
            .copied()
            .unwrap_or(LATE_RETRY);
        Some(delay.saturating_sub(at.elapsed()))
    }
}

/// `img(…)` sous `image_cache(pipeline)` arrive ici, à chaque image dessinée.
impl ImageCache for ImagePipeline {
    fn load(
        &mut self,
        resource: &Resource,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Result<Arc<RenderImage>, ImageCacheError>> {
        let uri = match resource {
            Resource::Uri(uri) => uri.to_string(),
            Resource::Path(path) => path.to_string_lossy().into_owned(),
            // Un actif embarqué (le logo en couleurs) : rien à borner ni à évincer — le chargeur
            // de GPUI le lit et le garde (sans cela, `icons::logo` ne se dessinait jamais sous le
            // cache d'une page).
            Resource::Embedded(_) => return window.use_asset::<gpui::ImgResourceLoader>(resource, cx),
        };
        self.via_img = true;
        let result = self.fetch(uri, window, cx);
        self.via_img = false;
        result
    }
}

impl ImagePipeline {
    /// L'image d'une adresse : prête, en cours (`None`) ou en échec. Chaque
    /// appel la tient « en service » pour l'image dessinée en cours.
    pub fn fetch(
        &mut self,
        uri: String,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Result<Arc<RenderImage>, ImageCacheError>> {
        let key = key_of(&uri);
        self.note_demand(key);
        if let Some(wait) = self.retry_wait(key) {
            if wait.is_zero() {
                self.start(key, uri, window, cx);
                return None;
            }
            // Réveiller la vue à l'échéance (une fois) : sans image dessinée,
            // rien ne réessaierait.
            if let Some(Entry {
                slot: Slot::Failed { wake, .. },
                ..
            }) = self.entries.get_mut(&key)
                && !*wake
            {
                {
                    *wake = true;
                    let view = window.current_view();
                    cx.spawn(async move |cx| {
                        cx.background_executor().timer(wait).await;
                        cx.update(|cx| cx.notify(view));
                    })
                    .detach();
                }
            }
        }
        let (tour, owner, offscreen) = (self.tour, self.owner, self.offscreen);
        match self.entries.get_mut(&key) {
            Some(entry) => {
                match entry.uses.iter_mut().find(|(who, _)| *who == owner) {
                    Some(use_) => use_.1 = tour,
                    None => entry.uses.push((owner, tour)),
                }
                if !offscreen {
                    entry.shown = Some((owner, tour));
                }
                entry.used_at = Instant::now();
                match &entry.slot {
                    Slot::Ready(image) => Some(Ok(image.clone())),
                    Slot::Loading => {
                        let view = window.current_view();
                        if !entry.waiting.contains(&view) {
                            entry.waiting.push(view);
                        }
                        // Vue par une boîte au moins à cette image : elle passe devant celles d'en dessous.
                        if entry.ticket.see(entry.shown == Some((owner, tour))) {
                            self.loader.slots.nudge();
                        }
                        None
                    }
                    Slot::Failed { .. } => Some(Err(ImageCacheError::Asset("échec".into()))),
                }
            }
            None => {
                self.start(key, uri, window, cx);
                // Lue avant la fenêtre : elle est là dès cette image.
                match self.entries.get(&key).map(|entry| &entry.slot) {
                    Some(Slot::Ready(image)) => Some(Ok(image.clone())),
                    _ => None,
                }
            }
        }
    }

    /// Une boîte qui ne se dessine plus (une carte loin dans sa rangée) TIENT son image : en service comme si elle
    /// la demandait, sans jamais la charger.
    pub(super) fn hold(&mut self, key: u64) {
        self.note_demand(key);
        let (tour, owner) = (self.tour, self.owner);
        if let Some(entry) = self.entries.get_mut(&key) {
            match entry.uses.iter_mut().find(|(who, _)| *who == owner) {
                Some(use_) => use_.1 = tour,
                None => entry.uses.push((owner, tour)),
            }
            entry.used_at = Instant::now();
        }
    }

    fn note_demand(&mut self, key: u64) {
        if let Some(open) = self.demands.last_mut() {
            open.push(key);
        }
    }

    /// `ImageBox` vient de peindre l'image avec ses vrais pixels : elle est
    /// dans l'atlas, sa copie processeur peut être rendue.
    pub fn mark_painted(&mut self, uri: &str) {
        if let Some(entry) = self.entries.get_mut(&key_of(uri)) {
            entry.painted = true;
        }
    }
}

#[cfg(test)]
#[path = "retry_tests.rs"]
mod retry_tests;
