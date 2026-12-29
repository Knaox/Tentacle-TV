//! Ce qui entoure la LECTURE des titres gardés, d'une intention à la
//! suivante : le titre en lecture locale, la purge programmée, la
//! resynchronisation en vol — et QUI voit le hors ligne.
//!
//! Le TypeScript tenait cela dans des variables de module (`nowPlaying.ts`,
//! `resync.ts`, le minuteur de purge d'`engineRuntime.ts`).

use super::resync::OfflineSyncResult;
use super::step::CLOSED;
use crate::context::CoreContext;
use crate::door::{Event, Refusal};
use crate::host::TaskHandle;
use crate::jellyfin::JellyfinError;
use crate::offline::engine::db::DbResult;
use crate::offline::engine::error::EngineError;
use crate::offline::events::OfflineEvent;
use crate::offline::state::{OfflineOpened, OfflineOwnership, OfflineState, OfflineWake};

/// Un profil est ouvert : le hors ligne appartient au compte de l'appareil,
/// la session du profil n'y écrit rien.
pub const PROFILE_SESSION: Refusal = Refusal("offline_profile_session");

#[derive(Default)]
pub struct OfflineLocalState {
    /// Le titre en cours de lecture LOCALE : la purge l'épargne, même
    /// battement périmé (une app restée derrière plus d'une minute).
    pub now_playing: Option<String>,
    /// Le réveil de la purge : à l'heure de la prochaine échéance.
    pub purge_wake: Option<OfflineWake>,
    pub purge_generation: u64,
    /// Une resynchronisation est en vol : une seule à la fois.
    pub syncing: bool,
    /// La reprise des photos d'avant est en vol (`offline::photo`) : une seule à la fois.
    pub photographing: bool,
    /// Ce que la dernière a rendu — ce que reçoit qui l'a demandée pendant qu'elle volait.
    pub last_sync: OfflineSyncResult,
    /// L'heure du dernier tour COMPLET (au plus un par minute, sauf `force`).
    pub last_full_sync_at: Option<i64>,
    /// Les titres entiers que le serveur a jugés en dernier (`runtime/verdicts.rs`).
    pub judged: Option<Vec<String>>,
    /// Quand un titre ARRIVÉ a été jugé pour la dernière fois : ceux qui le suivent de près attendent d'être plusieurs.
    pub arrivals_judged_at: Option<i64>,
    /// Des titres viennent d'être cachés : la question se reposera (une seule attente à la fois).
    pub asking_again: bool,
    /// Le serveur refuse de garder : la question se repose toute seule (`surface.rs`).
    pub asking_right: bool,
    /// Un droit a changé : la question se posera une seconde fois (une seule attente à la fois).
    pub confirming_right: bool,
    /// Quand les droits du compte ont été appris (heure murale, millisecondes).
    pub learned_ms: Option<i64>,
    /// Quand le compte (nom, droits, photo) a été relu, et ses langues échangées (heure murale, millisecondes).
    pub account_read_ms: Option<i64>,
    /// La fin de ses trente jours hors ligne s'annoncera (une seule attente à la fois).
    pub expiry: Option<TaskHandle>,
    pub languages_ms: Option<i64>,
}

impl OfflineLocalState {
    /// Arrête le réveil de la purge (le moteur se ferme).
    pub fn cancel_tasks(&mut self) {
        if let Some(wake) = self.purge_wake.take() {
            wake.task.cancel();
        }
        if let Some(expiry) = self.expiry.take() {
            expiry.cancel();
        }
    }
}

/// Un refus de la base locale, sans son message (il peut porter un chemin).
pub fn stored<T>(result: DbResult<T>) -> Result<T, Refusal> {
    result.map_err(|error| EngineError::from(error).into())
}

/// Lit (ou écrit) la base du moteur sans le faire avancer ; moteur fermé : `offline_closed`.
pub fn with_base<T>(
    context: &CoreContext,
    look: impl FnOnce(&OfflineOpened) -> Result<T, Refusal>,
) -> Result<T, Refusal> {
    context.read_state(|state: &OfflineState| look(state.opened.as_ref().ok_or(CLOSED)?))
}

/// Le compte qui VOIT le hors ligne : celui de l'appareil, quand la session
/// est la sienne. Pendant un profil (« Qui regarde ? »), personne : `None` —
/// le moteur continue en coulisse pour le compte, mais la session du profil
/// ne lit ni n'écrit rien de ses titres (règle du 21/10).
pub fn viewer(context: &CoreContext) -> Result<Option<String>, Refusal> {
    with_base(context, |opened| match &opened.ownership {
        OfflineOwnership::Session => match &opened.seen_user {
            Some(user) => Ok(Some(user.clone())),
            None => Err(JellyfinError::NoSession.into()),
        },
        OfflineOwnership::Account(_) | OfflineOwnership::Nobody => Ok(None),
    })
}

/// Le même, pour une ÉCRITURE : refusée pendant un profil.
pub fn writer(context: &CoreContext) -> Result<String, Refusal> {
    viewer(context)?.ok_or(PROFILE_SESSION)
}

/// La progression LOCALE a changé (position, vu) : listes et états se
/// relisent — jamais la source du lecteur, qui rechargerait le média.
pub fn announce_playback_changed(context: &CoreContext) {
    context.events.emit(&Event::Offline(OfflineEvent::PlaybackChanged));
}
