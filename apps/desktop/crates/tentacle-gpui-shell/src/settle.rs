//! OÙ EN EST la page d'arrivée (`pageSettled.ts` du web) : ses données là, puis ses images à l'écran. Elle est déjà
//! montrée : ce verdict dit quand elle est complète (la barre d'attente, le rideau d'un profil, le banc), il ne la
//! retient plus. COMMENT elle arrive : `transition.rs`.
use std::time::{Duration, Instant};

/// Au-delà, les DONNÉES de la page sont tenues pour ce qu'elle a.
pub const PAGE_HOLD_DATA: Duration = Duration::from_millis(1000);
/// Au-delà, ensuite, ses IMAGES à l'écran.
pub const PAGE_HOLD_IMAGES: Duration = Duration::from_millis(300);
/// Images de suite sans requête avant de croire les données complètes.
pub const QUIET_FRAMES: u32 = 2;
/// Rien n'attend une page au-delà (`HOLD_GUARD_MS` du web) : ni une page qui ne dit jamais qu'elle est prête, ni une
/// demande sans fin.
const GUARD: Duration = Duration::from_millis(1500);
/// Les premières images d'une page : ce qui y paraît était déjà là, aucune image ne s'y fond.
const POSED_FRAMES: u32 = 2;

/// La page d'arrivée, montrée, qui finit de se remplir.
#[derive(Clone, Copy, Debug)]
pub struct Arriving {
    pub since: Instant,
    frames: u32,
    pub settle: SettleState,
}

impl Arriving {
    pub fn new(now: Instant) -> Self {
        Self {
            since: now,
            frames: 0,
            settle: SettleState::new(now),
        }
    }

    /// Une image de plus. `claimed` : ce que la page dit elle-même, quand elle en sait plus que nous. Rend vrai
    /// quand elle est complète.
    pub fn advance(&mut self, now: Instant, queries: usize, images: usize, claimed: Option<bool>) -> bool {
        self.frames += 1;
        self.settle.advance(now, queries, images);
        claimed.unwrap_or(self.settle.settled) || now - self.since >= GUARD
    }

    /// Une page déjà vue est entière à ses premières images : ses affiches y sont posées, sans fondu.
    pub fn posed(&self) -> bool {
        self.frames <= POSED_FRAMES
    }
}

/// `SettleState` de `pageSettled.ts`.
#[derive(Clone, Copy, Debug)]
pub struct SettleState {
    mounted_at: Instant,
    quiet_frames: u32,
    data_at: Option<Instant>,
    /// Les données ont été tenues pour complètes par le PLAFOND, pas par le calme.
    pub data_by_cap: bool,
    pub settled: bool,
}

impl SettleState {
    pub fn new(now: Instant) -> Self {
        Self {
            mounted_at: now,
            quiet_frames: 0,
            data_at: None,
            data_by_cap: false,
            settled: false,
        }
    }

    /// Les données sont-elles tenues pour complètes ?
    pub fn has_data(&self) -> bool {
        self.data_at.is_some()
    }

    /// `advanceSettle` : une image de plus — où en est la page ? `pending_images` : ses images à l'écran qui
    /// chargent, et celles qu'une boîte vient seulement de savoir qu'elle demandera
    /// (`images::about_to_ask`) — une affiche n'est demandée qu'une fois sa boîte mesurée, une image après
    /// ses données. Compter celles-là dispense d'attendre des images de plus « au cas où » : une page dont
    /// tout est déjà là se montre à l'image suivante (relevé du 24/12 : trois de trop à chaque retour).
    pub fn advance(&mut self, now: Instant, pending_queries: usize, pending_images: usize) {
        if self.settled {
            return;
        }
        if self.data_at.is_none() {
            self.quiet_frames = if pending_queries == 0 { self.quiet_frames + 1 } else { 0 };
            if self.quiet_frames >= QUIET_FRAMES || now - self.mounted_at >= PAGE_HOLD_DATA {
                self.data_at = Some(now);
                self.data_by_cap = self.quiet_frames < QUIET_FRAMES;
            }
        }
        let Some(at) = self.data_at else {
            return;
        };
        self.settled = pending_images == 0 || now - at >= PAGE_HOLD_IMAGES;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn donnees_puis_images() {
        let t0 = Instant::now();
        let mut state = SettleState::new(t0);
        state.advance(t0, 2, 5);
        assert!(!state.settled);
        // Deux images sans requête : les données sont tenues pour complètes.
        state.advance(t0 + Duration::from_millis(16), 0, 3);
        state.advance(t0 + Duration::from_millis(32), 0, 3);
        assert!(!state.settled, "des images chargent encore");
        state.advance(t0 + Duration::from_millis(48), 0, 0);
        assert!(state.settled, "plus rien ne charge : elle se montre");
    }

    #[test]
    fn une_affiche_demandee_apres_les_donnees_retient_l_arrivee() {
        let t0 = Instant::now();
        let mut state = SettleState::new(t0);
        // Données complètes ; les boîtes des affiches viennent de se mesurer, aucune n'est demandée…
        state.advance(t0, 0, 0);
        state.advance(t0 + Duration::from_millis(8), 0, 1);
        assert!(
            !state.settled,
            "une image à demander retient comme une image qui charge"
        );
        // …puis les affiches se mettent à charger : l'arrivée attend.
        state.advance(t0 + Duration::from_millis(16), 0, 6);
        assert!(!state.settled);
        state.advance(t0 + Duration::from_millis(100), 0, 0);
        assert!(state.settled);
    }

    #[test]
    fn une_page_dont_tout_est_la_se_montre_a_l_image_suivante() {
        let t0 = Instant::now();
        let mut state = SettleState::new(t0);
        state.advance(t0, 0, 0);
        assert!(!state.settled, "née, pas encore dessinée");
        state.advance(t0 + Duration::from_millis(8), 0, 0);
        assert!(state.settled);
    }

    #[test]
    fn une_page_qui_parle_d_elle_meme_est_crue_mais_pas_pour_toujours() {
        let t0 = Instant::now();
        let mut page = Arriving::new(t0);
        assert!(!page.advance(t0, 0, 0, Some(false)));
        assert!(!page.advance(t0 + Duration::from_millis(500), 0, 0, Some(false)));
        assert!(page.advance(t0 + Duration::from_millis(1500), 0, 0, Some(false)));
        assert!(Arriving::new(t0).advance(t0, 4, 9, Some(true)));
    }

    #[test]
    fn plafonds() {
        let t0 = Instant::now();
        let mut state = SettleState::new(t0);
        state.advance(t0 + Duration::from_millis(1000), 4, 9);
        assert!(!state.settled);
        state.advance(t0 + Duration::from_millis(1300), 4, 9);
        assert!(state.settled, "1 000 ms de données + 300 ms d'images");
    }
}
