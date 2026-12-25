//! Les hôtes de page et leurs images : qui se sert de quoi.
//!
//! Une page rendue en vue mise en cache ne redemande pas ses images à chaque
//! image dessinée. Une image reste donc « en service » tant que le DERNIER
//! rendu de l'hôte de sa page l'a demandée ; l'hôte parti, elle ne sert plus.

use std::sync::Arc;
use std::time::Instant;

use gpui::{App, ImageCacheError, RenderImage, Window};

use super::eviction::UNUSED_MAX_AGE;
use super::pipeline::{Entry, ImagePipeline, Slot};

/// Une image de la dernière page quittée (à `left`) sert-elle encore ? Celles qui chargent vont au bout.
fn kept_after_leaving(entry: &Entry, left: Instant) -> bool {
    let unseen = matches!(entry.slot, Slot::Ready(_)) && !entry.painted;
    !unseen && left.elapsed() < UNUSED_MAX_AGE
}

impl ImagePipeline {
    /// Un hôte de page commence son rendu (ou sa mise en place) : les
    /// demandes qui suivent sont les siennes.
    pub fn enter_owner(&mut self, owner: u64) {
        self.owner = owner;
        self.owner_tours.insert(owner, (self.tour, None));
    }

    /// Pose l'hôte des demandes qui SUIVENT, sans dater de rendu (I-6) : après un calque (page, barre),
    /// les demandes d'un autre calque ne lui sont plus comptées. 0 : hors de tout hôte.
    pub fn set_owner(&mut self, owner: u64) {
        self.owner = owner;
    }

    /// L'hôte d'une page quittée : ses images ne servent plus — sauf celles de la DERNIÈRE page
    /// quittée, gardées en service `UNUSED_MAX_AGE` (30 s) : un retour d'Octave, de la fiche ou du
    /// lecteur dans ce délai retrouve ses images DÉCODÉES (le fond de la bannière coûtait 70 ms de
    /// décodage, et la transition attendait les images à l'écran : besoin d'`octave`, F-8). Celles qu'elle a
    /// PEINTES seulement : une affiche arrivée à l'approche, ou trop tard pour paraître, tient encore ses pixels en
    /// mémoire vive (27 Mo pour une bibliothèque défilée puis quittée), et elle est déjà sur le disque.
    pub fn forget_owner(&mut self, owner: u64) {
        let Some((tour, _)) = self.owner_tours.remove(&owner) else {
            return;
        };
        // Une seule page gardée : la précédente redevient une page quittée ordinaire.
        self.owner_tours.retain(|_, (_, left)| left.is_none());
        self.owner_tours.insert(owner, (tour, Some(Instant::now())));
        if self.owner == owner {
            self.owner = 0;
        }
    }

    /// On quitte la page de cet hôte : celles de ses images qui attendent encore passent après celles de la
    /// page qui arrive.
    pub fn step_back(&mut self, owner: u64) {
        let theirs = self
            .entries
            .values()
            .filter(|entry| matches!(entry.slot, Slot::Loading) && entry.uses.iter().all(|(who, _)| *who == owner));
        // Tous les billets changent, sans s'arrêter au premier.
        if theirs.filter(|entry| entry.ticket.see(false)).count() > 0 {
            self.loader.slots.nudge();
        }
    }

    /// L'image sert-elle encore ? Oui si un hôte vivant l'a demandée à son
    /// dernier rendu (ou, hors page, pendant la dernière image dessinée).
    pub(super) fn in_service(&self, entry: &Entry) -> bool {
        entry.uses.iter().any(|(owner, tour)| match owner {
            0 => tour + 1 >= self.tour,
            _ => self
                .owner_tours
                .get(owner)
                .is_some_and(|(last, left)| last == tour && left.is_none_or(|at| kept_after_leaving(entry, at))),
        })
    }

    /// Comme `fetch`, en disant si la boîte est À L'ÉCRAN : seules les images visibles retiennent
    /// l'arrivée d'une page (`countPendingImages` du web) — pas celles qu'on charge à l'approche.
    pub fn fetch_in_view(
        &mut self,
        uri: String,
        on_screen: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Result<Arc<RenderImage>, ImageCacheError>> {
        self.offscreen = !on_screen;
        let result = self.fetch(uri, window, cx);
        self.offscreen = false;
        result
    }

    /// Une boîte à l'écran vient de se mesurer : son image, pas encore demandée, le sera à l'image suivante.
    pub(super) fn will_ask(&mut self) {
        self.about_to_ask = Some((self.owner, self.tour));
    }

    /// La dernière image dessinée a-t-elle laissé à cet hôte une image à l'écran encore À DEMANDER ? Vrai,
    /// son arrivée n'est pas posée, même si rien ne charge ; faux et rien ne charge : tout ce qu'elle montre
    /// est peint. (À lire en tête d'image, le tour déjà ouvert.)
    pub fn about_to_ask(&self, owner: u64) -> bool {
        self.about_to_ask == Some((owner, self.tour.saturating_sub(1)))
    }

    /// Les images À L'ÉCRAN de cet hôte, demandées à son dernier rendu, qui chargent encore
    /// (`pendingImages` de la transition de page : la page d'arrivée seule).
    pub fn loading_on_screen(&self, owner: u64) -> usize {
        let Some((tour, _)) = self.owner_tours.get(&owner) else {
            return 0;
        };
        self.entries
            .values()
            .filter(|entry| matches!(entry.slot, Slot::Loading) && entry.shown == Some((owner, *tour)))
            .count()
    }
}
