//! L'ORCHESTRATEUR des transferts : un seul à la fois, FIFO, reprise au
//! démarrage, pause, reprise, annulation.
//!
//! Portage de `core/engine.ts` (offline-core). Le TypeScript attendait le
//! pilote dans une fonction asynchrone ; ici le moteur est une machine à
//! ÉVÈNEMENTS : chaque geste et chaque rapport du pilote natif entre par une
//! méthode, qui écrit la base et rend ce que l'hôte doit faire
//! (`EngineOutput`). Rien ne s'entrelace : le cœur est mono-fil.
//!
//! Les identifiants de connexion vivent EN MÉMOIRE seulement — jamais en base.
//! Ce que la plateforme règle (places, réseau autorisé) arrive par
//! `EngineLimits`, relu à chaque `pump`.

use std::collections::BTreeMap;

use rusqlite::Connection;

use super::engine_types::{EngineLimits, EngineOutput, PARALLEL_CEILING, Provider, may_start};
use super::error::EngineResult;
use super::files::Volume;
use super::queue::{
    count_queued, next_queued, normalize_on_engine_start, requeue_system_pauses, set_phase, set_status, suspend_queued,
};
use super::retry::{count_awaiting_retry, next_retry_due_at, requeue_due_retries};
use super::rows::OfflineStatus;
use super::transfer::TransferFlags;
use crate::offline::rules::retry::{
    NETWORK_RETRY_DELAYS_MS, OfflineHoldState, OfflineHoldTracker, OfflineNetworkRetryLadder, PREPARE_PHASE,
    enters_prepare,
};

pub struct OfflineEngine {
    pub(super) db: Connection,
    pub(super) volume: Volume,
    pub(super) provider: Option<Provider>,
    pub(super) limits: EngineLimits,
    pub(super) active: BTreeMap<i64, super::attempt::Active>,
    pub(super) busy: bool,
    /// Entre `suspend_for_system` et `resume_system_pauses` : les conditions manquent.
    pub(super) system_suspended: bool,
    /// Coupures réseau d'affilée : la marche de leur relance.
    pub(super) network_retries: OfflineNetworkRetryLadder,
    pub(super) hold: OfflineHoldTracker,
    pub(super) out: Vec<EngineOutput>,
    /// Compte les sessions de transcodage ouvertes (leur identifiant en
    /// dépend quand personne ne le tire au hasard).
    pub(super) sessions: u32,
    /// L'ALÉA donné par l'appelant : un identifiant de session de transcodage
    /// par appel. Le moteur ne connaît ni l'hôte ni son hasard.
    pub(super) session_ids: Option<Box<dyn FnMut() -> String>>,
}

impl OfflineEngine {
    /// `db` : la base locale, déjà ouverte et migrée (`db::open`).
    pub fn new(db: Connection, volume: Volume) -> Self {
        Self {
            db,
            volume,
            provider: None,
            limits: EngineLimits::default(),
            active: BTreeMap::new(),
            busy: false,
            system_suspended: false,
            network_retries: OfflineNetworkRetryLadder::new(NETWORK_RETRY_DELAYS_MS.to_vec()),
            hold: OfflineHoldTracker::default(),
            out: Vec::new(),
            sessions: 0,
            session_ids: None,
        }
    }

    pub fn db(&self) -> &Connection {
        &self.db
    }

    pub fn volume(&self) -> &Volume {
        &self.volume
    }

    pub fn provider(&self) -> Option<&Provider> {
        self.provider.as_ref()
    }

    /// Les transferts en vol : ce que la réparation de l'espace épargne.
    pub fn active_file_ids(&self) -> Vec<i64> {
        self.active.keys().copied().collect()
    }

    /// D'où viennent les identifiants des sessions de transcodage du direct :
    /// l'aléa de l'hôte, donné par l'appelant (`context.random`). Sans lui,
    /// ils se déduisent de l'heure, du fichier et d'un compteur.
    pub fn set_session_ids(&mut self, draw: impl FnMut() -> String + 'static) {
        self.session_ids = Some(Box::new(draw));
    }

    /// L'échelle des relances d'une COUPURE réseau ; vide : aucune relance
    /// seule, la pause attend un évènement (le banc d'essai).
    pub fn set_network_retry_delays(&mut self, delays_ms: &[i64]) {
        let delays = delays_ms.iter().map(|delay| *delay as f64).collect();
        self.network_retries = OfflineNetworkRetryLadder::new(delays);
    }

    pub fn is_active(&self, file_id: i64) -> bool {
        self.active.contains_key(&file_id)
    }

    /// Ce qui tient la plateforme en ce moment.
    pub fn held(&self) -> OfflineHoldState {
        self.hold.current()
    }

    /// L'heure de la prochaine relance programmée : l'hôte y rappelle
    /// `sweep_retries` (et au retour au premier plan, pour les échéances passées).
    pub fn next_wake_at(&self) -> EngineResult<Option<i64>> {
        Ok(next_retry_due_at(&self.db)?)
    }

    /// Transferts en cours, en file ET en attente d'une relance — ce qu'une
    /// fermeture interromprait. Sans identifiants, rien ne peut partir : une
    /// file qui attend une reconnexion n'est pas « en cours ».
    pub fn pending(&self) -> EngineResult<i64> {
        if self.provider.is_none() {
            return Ok(0);
        }
        let active = i64::try_from(self.active.len()).unwrap_or(i64::MAX);
        Ok(active + count_queued(&self.db)? + count_awaiting_retry(&self.db)?)
    }

    /// Rend ce que l'hôte doit faire, et vide la liste.
    pub(super) fn drain(&mut self) -> Vec<EngineOutput> {
        std::mem::take(&mut self.out)
    }

    /// La réserve que la plateforme laisse libre sur le disque.
    pub fn margin_bytes(&self) -> i64 {
        self.limits.margin_bytes
    }

    pub fn limits(&self) -> &EngineLimits {
        &self.limits
    }

    /// Les bascules d'un transfert en vol ; `None` : il ne l'est pas.
    pub fn flags_of(&self, file_id: i64) -> Option<TransferFlags> {
        self.active.get(&file_id).map(|active| active.flags)
    }

    /// Ce que la plateforme règle a changé : la file est relue.
    /// La règle des données mobiles suit aussi ce qui est déjà en vol : une tâche remise au système garde la sienne.
    pub fn set_limits(&mut self, limits: EngineLimits, now_ms: i64) -> EngineResult<Vec<EngineOutput>> {
        let allowed = limits.cellular;
        if std::mem::replace(&mut self.limits, limits).cellular != allowed {
            let flying = self.active.keys();
            (self.out).extend(flying.map(|&file_id| EngineOutput::Cellular { file_id, allowed }));
        }
        self.pump(now_ms)?;
        Ok(self.drain())
    }

    /// Démarrage ou reconnexion : pose le fournisseur, normalise la file
    /// (transferts interrompus et pauses système → `queued`), relance.
    pub fn start(&mut self, provider: Provider, now_ms: i64) -> EngineResult<Vec<EngineOutput>> {
        self.provider = Some(provider);
        self.system_suspended = false;
        // Moteur vivant (reconnexion) : les transferts qui tournent ne sont
        // pas « interrompus » — les remettre en file les lancerait deux fois
        // sur le même `.part`. Seules les pauses système sont rattrapées.
        if self.active.is_empty() {
            normalize_on_engine_start(&self.db, now_ms)?;
        } else {
            requeue_system_pauses(&self.db, now_ms)?;
        }
        self.out.push(EngineOutput::Changed);
        self.pump(now_ms)?;
        Ok(self.drain())
    }

    /// Rafraîchit le fournisseur sans re-normaliser (jeton renouvelé).
    pub fn set_provider(&mut self, provider: Provider) {
        self.provider = Some(provider);
    }

    /// Plus personne au nom de qui tirer (session fermée) : rien de neuf ne
    /// part ; ce qui est en vol finit avec ce qu'il a reçu.
    pub fn clear_provider(&mut self) {
        self.provider = None;
    }

    /// La mise en file vient d'écrire une ligne : la file est relue.
    pub fn enqueued(&mut self, now_ms: i64) -> EngineResult<Vec<EngineOutput>> {
        self.out.push(EngineOutput::Changed);
        self.pump(now_ms)?;
        Ok(self.drain())
    }

    /// Un titre vient d'être RETIRÉ de la base, hors de tout transfert en vol
    /// (`store::delete_claim`) : la liste est à relire, et ce qui tenait la
    /// plateforme — une relance qui l'attendait — est recompté.
    pub fn removed(&mut self, file_id: i64) -> EngineResult<Vec<EngineOutput>> {
        self.hold.forget(file_id as f64);
        self.out.push(EngineOutput::Changed);
        self.update_activity()?;
        Ok(self.drain())
    }

    /// Lance des transferts tant qu'il y a des places ET des fichiers en file.
    /// PASSAGE OBLIGÉ de toute variation d'activité : la bascule
    /// occupé / inoccupé se calcule ici, une fois.
    pub(super) fn pump(&mut self, now_ms: i64) -> EngineResult<()> {
        if self.limits.can_transfer == Some(false) {
            if suspend_queued(&self.db, now_ms)? > 0 {
                self.out.push(EngineOutput::Changed);
            }
        } else {
            self.start_what_can_run(now_ms)?;
        }
        self.update_activity()
    }

    /// Remet en file ce dont l'échéance de relance est atteinte. L'hôte
    /// l'appelle à l'heure de `next_wake_at`, et au retour au premier plan :
    /// le système gèle les minuteurs en arrière-plan.
    pub fn sweep_retries(&mut self, now_ms: i64) -> EngineResult<Vec<EngineOutput>> {
        if requeue_due_retries(&self.db, now_ms)? > 0 {
            self.out.push(EngineOutput::Changed);
            self.pump(now_ms)?;
        }
        Ok(self.drain())
    }

    fn start_what_can_run(&mut self, now_ms: i64) -> EngineResult<()> {
        let Some(provider) = self.provider.clone() else {
            return Ok(());
        };
        let all = self.limits.parallel.clamp(1, PARALLEL_CEILING);
        let music = self.limits.music_parallel.clamp(0, PARALLEL_CEILING);
        loop {
            let Some(file) = next_queued(&self.db)? else {
                return Ok(());
            };
            // Toute musique garde ses places ; seule une route du serveur « prépare ».
            let is_music = file.source_path.is_some();
            let total = i64::try_from(self.active.len()).unwrap_or(i64::MAX);
            let music_active = i64::try_from(self.active.values().filter(|active| active.music).count()).unwrap_or(0);
            if !may_start(is_music, total, music_active, all, music) {
                return Ok(());
            }
            // Le statut passe à `downloading` AVANT tout le reste : sans ça,
            // le tour de boucle suivant reprendrait le même fichier.
            set_status(&self.db, file.id, OfflineStatus::Downloading, None, now_ms)?;
            // Un titre de musique : « Préparation… » jusqu'à la première réponse.
            if enters_prepare(file.source_path.as_deref(), file.phase.as_deref()) {
                set_phase(&self.db, file.id, Some(PREPARE_PHASE), now_ms)?;
            }
            self.hold.forget(file.id as f64);
            self.begin_attempt(&provider, file, is_music, now_ms)?;
        }
    }

    /// Ne notifie qu'aux transitions.
    pub(super) fn update_activity(&mut self) -> EngineResult<()> {
        let busy = !self.active.is_empty();
        if busy != self.busy {
            self.busy = busy;
            self.out.push(EngineOutput::Busy(busy));
        }
        let awaiting_retry = next_retry_due_at(&self.db)?.is_some();
        if let Some(state) = self.hold.update(busy, awaiting_retry) {
            self.out.push(EngineOutput::Held(state));
        }
        Ok(())
    }
}
