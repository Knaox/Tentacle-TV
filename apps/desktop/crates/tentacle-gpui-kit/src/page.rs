//! Ce qu'une PAGE lit de la coquille sans la connaître : SON défilement (la barre du haut en tire
//! son assise, l'historique s'en souvient) et l'état de la transition de page.
//!
//! Une page prend SA poignée UNE fois, à sa construction (`page::scroll(cx)`), et la pose par
//! `.track_scroll(&handle)` sur son conteneur qui défile ; une liste virtualisée dit son
//! défilement à la main (`page::set_scroll_top`). Chaque navigation ouvre une poignée neuve, au
//! défilement qu'on avait laissé sur cette entrée de l'historique.
//!
//! `page::entrances_blocked(cx)` : une page qui en REMPLACE une autre arrive POSÉE — « la
//! transition de page est son entrée » : elle ne rejoue pas ses animations d'entrée.
pub use crate::place::{
    COLUMN_INSET, COLUMN_THIN, COLUMN_WIDTH, PAD_LEFT, PAD_RIGHT, Place, TOP, bleed, bleed_right, bleeds, bounds,
    claim_bleed, claim_dark_band, claim_dark_scene, height, lights, place, reset_bleed, scene_height, set_place,
    speaks, width,
};
pub(crate) use crate::place::{dark_scene, flat_scene, in_silence, scenes_in, shore_height, shore_in};

/// L'aplat sous la page affichée : le sien, sombre même en clair sous une scène (`claim_dark_scene`).
pub fn ground() -> gpui::Rgba {
    if dark_scene() {
        crate::theme::dark_page_ground()
    } else {
        crate::theme::page_palette().surface_0
    }
}

use std::cell::{Cell, RefCell};
use std::time::{Duration, Instant};

use gpui::{App, Global, Pixels, ScrollHandle, Window, point, px};

/// La largeur de la barre de défilement de la page, que la coquille RÉSERVE à droite de toute page
/// (comme le web : `::-webkit-scrollbar { width: 8px }`) : dans une fenêtre de 1440, une page — et
/// la barre du haut — font 1432 de large. Une page n'en tient pas compte : son parent l'a déjà fait.
pub const SCROLLBAR_WIDTH: f32 = 8.0;

struct PageScroll {
    handle: ScrollHandle,
    manual: Cell<Option<Pixels>>,
    own: RefCell<Option<ScrollHandle>>,
    returning: Cell<Option<Returning>>,
}

/// Une hauteur à rendre à une page qui n'a pas encore son contenu.
#[derive(Clone, Copy)]
struct Returning {
    to: Pixels,
    /// Où on l'a mise en attendant : ailleurs, c'est que l'utilisateur a défilé.
    at: Pixels,
    since: Instant,
}

impl Global for PageScroll {}

pub(crate) fn install(cx: &mut App) {
    cx.set_global(PageScroll {
        handle: ScrollHandle::new(),
        manual: Cell::new(None),
        own: RefCell::new(None),
        returning: Cell::new(None),
    });
    cx.set_global(TransitionStatus::default());
}

/// Une navigation commence : poignée neuve pour la page d'arrivée, au défilement à lui rendre
/// (la coquille seule l'appelle).
pub fn reset_scroll(restored: Pixels, cx: &mut App) {
    let scroll = cx.global_mut::<PageScroll>();
    scroll.handle = ScrollHandle::new();
    scroll.handle.set_offset(point(px(0.0), -restored));
    scroll.manual.set(None);
    scroll.own.replace(None);
    scroll.returning.set((restored > px(0.0)).then(|| Returning {
        to: restored,
        at: restored,
        since: Instant::now(),
    }));
}

/// La racine, à chaque rendu : une page retrouvée descend à sa hauteur dès que son contenu y va (GPUI
/// borne le défilement à ce qui est déjà là). Laissée tranquille au premier geste, ou après 3 s.
pub fn settle_scroll(window: &Window, cx: &App) {
    const PATIENCE: Duration = Duration::from_secs(3);
    let scroll = cx.global::<PageScroll>();
    let Some(mut returning) = scroll.returning.get() else {
        return;
    };
    let (top, room) = (-scroll.handle.offset().y, scroll.handle.max_offset().y);
    // Bornée par GPUI au contenu présent, ou là où on l'avait mise : personne n'y a touché.
    let untouched = (top - returning.at).abs() < px(1.0) || (top - room).abs() < px(1.0);
    if !untouched || returning.since.elapsed() > PATIENCE {
        scroll.returning.set(None);
        return;
    }
    if room >= returning.to {
        scroll.handle.set_offset(point(px(0.0), -returning.to));
        scroll.returning.set(None);
        return;
    }
    returning.at = top;
    scroll.returning.set(Some(returning));
    window.request_animation_frame();
}

/// Une page qui défile dans SON cadre (la page d'extension, comme le cadre `tentacle://plugin` de la
/// référence : sous la barre du haut, il défile en lui-même) le dit avec sa poignée. La coquille ne
/// lui réserve alors aucune gouttière, la barre du haut ne prend pas d'assise, et la barre de
/// défilement se pose en surimpression sur ce cadre. Oublié à chaque navigation.
pub fn set_own_scroll(handle: &ScrollHandle, cx: &App) {
    cx.global::<PageScroll>().own.replace(Some(handle.clone()));
}

/// La poignée d'une page qui défile dans son cadre (`set_own_scroll`), s'il y en a une.
pub fn own_scroll(cx: &App) -> Option<ScrollHandle> {
    cx.global::<PageScroll>().own.borrow().clone()
}

/// La poignée du défilement de la page — à prendre UNE fois, dans le constructeur de la page.
pub fn scroll(cx: &App) -> ScrollHandle {
    cx.global::<PageScroll>().handle.clone()
}

/// Défilement donné à la main (liste virtualisée), en points depuis le haut.
pub fn set_scroll_top(top: Pixels, cx: &App) {
    cx.global::<PageScroll>().manual.set(Some(top));
}

/// Combien la page a défilé, en points (≥ 0).
pub fn scroll_top(cx: &App) -> Pixels {
    let scroll = cx.global::<PageScroll>();
    scroll
        .manual
        .get()
        .unwrap_or_else(|| -scroll.handle.offset().y)
        .max(px(0.0))
}

/// Les entrées de l'arrivée restent coupées jusqu'à la fin de la sortie (`EXIT_MS + 80`).
const ENTRANCES_GUARD: Duration = Duration::from_millis(200);

/// Ce que les pages et le banc lisent de la transition.
#[derive(Default)]
struct TransitionStatus {
    /// Une page en remplace une autre : de sa naissance à la fin du fondu, et tant qu'elle se remplit.
    busy: bool,
    /// La page d'arrivée se MONTRE (la page quittée commence à s'effacer par-dessus).
    revealed: bool,
    /// L'instant où elle s'est montrée.
    revealed_at: Option<Instant>,
    /// Le numéro de la page d'arrivée (monte à chaque naissance) et ce qu'elle a dit de son arrivée.
    arrival_epoch: u64,
    claim: Option<Arrival>,
    /// Les repères de la page d'arrivée (la mesure de l'instantané) : son contenu propre dessiné,
    /// son image principale posée.
    marks: [Option<Instant>; 2],
}

/// Ce qu'une page dit d'elle-même pour la MESURE de l'instantané (`navTimes` du banc, comparé à
/// CEF par `recette`) : la PREMIÈRE image où son contenu PROPRE est dessiné (la fiche : son bouton
/// « Lecture » ; une bibliothèque : une affiche ; l'accueil : la bannière — jamais un squelette), et
/// celle où son image PRINCIPALE est posée (le décor de la fiche, la bannière).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArrivalMark {
    Content = 0,
    MainImage = 1,
}

/// Dans le rendu de la page, quand c'est vrai : seule la première fois compte (bon marché ensuite).
pub fn mark_arrival(mark: ArrivalMark, cx: &mut App) {
    let slot = &mut cx.global_mut::<TransitionStatus>().marks[mark as usize];
    slot.get_or_insert_with(Instant::now);
}

/// Les repères de la dernière page née : (contenu, image principale).
pub fn arrival_marks(cx: &App) -> (Option<Instant>, Option<Instant>) {
    let marks = cx.global::<TransitionStatus>().marks;
    (marks[0], marks[1])
}

/// Ce qu'une page dit de son arrivée quand elle en sait plus que la coquille (`PageArrivalGate` du
/// web) : la fiche, qui attend ses images décodées, ou qu'un calque couvre déjà.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Arrival {
    /// La page a de quoi se montrer.
    pub ready: bool,
    /// La page quittée part d'un coup, sans fondu (quelque chose couvre déjà l'écran).
    pub instant: bool,
}

/// La prise en main de l'arrivée par SA page (`page::claim_arrival`, dans son constructeur) : un
/// jeton de la naissance de la page — une page quittée qui parlerait encore n'y touche pas.
#[derive(Clone, Copy, Debug)]
pub struct ArrivalClaim {
    epoch: u64,
}

impl ArrivalClaim {
    /// Dit où en est la page (à chaque changement). Prête ou non, elle est à l'écran depuis le clic ; ce
    /// qui l'attend (la barre fine, le rideau d'un profil) attend 1 500 ms au plus.
    pub fn report(&self, arrival: Arrival, cx: &mut App) {
        let status = cx.global_mut::<TransitionStatus>();
        if status.arrival_epoch == self.epoch {
            status.claim = Some(arrival);
        }
    }

    /// La page est-elle MONTRÉE ? Vrai dès le clic ; faux pendant qu'un mouvement l'amène encore. Une
    /// chorégraphie qui accompagne l'arrivée (le vol de l'affiche vers la fiche) part de ce signal :
    /// la coquille réveille la page (`cx.notify()`) à l'instant où elle se montre.
    pub fn revealed(&self, cx: &App) -> bool {
        let status = cx.global::<TransitionStatus>();
        status.arrival_epoch != self.epoch || status.revealed || !status.busy
    }
}

/// Une page prend la main sur son arrivée : la coquille ne juge plus seule quand elle est complète
/// (requêtes puis images), elle s'en remet à ce que la page `report`e. À appeler dans le CONSTRUCTEUR de la page.
pub fn claim_arrival(cx: &mut App) -> ArrivalClaim {
    let status = cx.global_mut::<TransitionStatus>();
    status.claim.get_or_insert_default();
    ArrivalClaim {
        epoch: status.arrival_epoch,
    }
}

/// La coquille : une page d'arrivée va naître (avant sa construction).
pub fn begin_arrival(cx: &mut App) {
    let status = cx.global_mut::<TransitionStatus>();
    status.arrival_epoch += 1;
    status.claim = None;
    status.marks = [None; 2];
}

/// La coquille : ce que la page d'arrivée a dit d'elle-même (`None` : elle n'a rien pris en main).
pub fn claimed_arrival(cx: &App) -> Option<Arrival> {
    cx.global::<TransitionStatus>().claim
}

impl Global for TransitionStatus {}

/// La coquille dit qu'une transition commence (la page d'arrivée naît) ou finit (la
/// page quittée est partie).
pub fn set_transition_busy(busy: bool, cx: &mut App) {
    let status = cx.global_mut::<TransitionStatus>();
    if busy {
        status.revealed = false;
    } else if !status.revealed {
        status.revealed = true;
        status.revealed_at = Some(Instant::now());
    }
    status.busy = busy;
}

/// La coquille dit que la page d'arrivée se MONTRE : la page quittée commence son fondu.
pub fn set_revealed(cx: &mut App) {
    let status = cx.global_mut::<TransitionStatus>();
    status.revealed = true;
    status.revealed_at = Some(Instant::now());
}

/// Une transition de page est-elle en cours, fondu de la page quittée compris ? (Le banc attend
/// qu'elle finisse ; un rideau d'arrivée aussi.)
pub fn transition_in_progress(cx: &App) -> bool {
    cx.global::<TransitionStatus>().busy
}

/// Les ENTRÉES d'une page (rangées qui montent, fondus d'apparition) sont-elles coupées ? Vrai pour
/// une page qui en remplace une autre : elle arrive posée.
pub fn entrances_blocked(cx: &App) -> bool {
    let status = cx.global::<TransitionStatus>();
    (status.busy && !status.revealed) || status.revealed_at.is_some_and(|at| at.elapsed() < ENTRANCES_GUARD)
}
