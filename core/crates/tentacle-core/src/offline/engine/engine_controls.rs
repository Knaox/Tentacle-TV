//! Les gestes sur l'orchestrateur : pause, reprise, annulation, suspension
//! et reprise SYSTÈME (suite de `engine.rs`, portage de `core/engine.ts`).

use super::engine::OfflineEngine;
use super::engine_types::EngineOutput;
use super::error::EngineResult;
use super::gestures::{cancel_file, pause_file, resume_file};
use super::paths::safe_join;
use super::queue::{get_file, requeue_system_pauses, set_paused_by_user, suspend_queued};
use crate::offline::direct::segments::discard_work;

impl OfflineEngine {
    pub(super) fn signal(&mut self, file_id: i64) {
        if let Some(active) = self.active.get(&file_id) {
            self.out.push(EngineOutput::Signal {
                file_id,
                flags: active.flags,
            });
        }
    }

    pub fn pause(&mut self, file_id: i64, now_ms: i64) -> EngineResult<Vec<EngineOutput>> {
        let flags = self.active.get_mut(&file_id).map(|active| &mut active.flags);
        pause_file(&self.db, file_id, flags, now_ms)?;
        self.signal(file_id);
        self.hold.forget(file_id as f64);
        self.out.push(EngineOutput::Changed);
        self.update_activity()?;
        Ok(self.drain())
    }

    pub fn resume(&mut self, file_id: i64, now_ms: i64) -> EngineResult<Vec<EngineOutput>> {
        let stopping = self
            .active
            .get(&file_id)
            .is_some_and(|active| active.flags.pause && !active.flags.cancel);
        if stopping {
            // Le transfert n'a pas encore rendu la main : sa fin le remettra en file.
            set_paused_by_user(&self.db, file_id, false)?;
        } else {
            resume_file(&self.db, file_id, now_ms)?;
        }
        self.out.push(EngineOutput::Changed);
        self.pump(now_ms)?;
        Ok(self.drain())
    }

    /// Relance les pauses SYSTÈME (réveil de veille, retour du réseau). Les
    /// pauses explicites ne bougent pas.
    pub fn resume_system_pauses(&mut self, now_ms: i64) -> EngineResult<Vec<EngineOutput>> {
        self.system_suspended = false;
        if self.provider.is_some() && requeue_system_pauses(&self.db, now_ms)? > 0 {
            self.out.push(EngineOutput::Changed);
            self.pump(now_ms)?;
        }
        Ok(self.drain())
    }

    /// Pause SYSTÈME de tout ce qui tourne ou attend — réseau cellulaire
    /// quand seul le Wi-Fi est autorisé. `paused_by_user` reste à 0 :
    /// `resume_system_pauses` relance tout au retour des conditions.
    pub fn suspend_for_system(&mut self, now_ms: i64) -> EngineResult<Vec<EngineOutput>> {
        self.system_suspended = true;
        let running: Vec<i64> = self.active.keys().copied().collect();
        for file_id in &running {
            if let Some(active) = self.active.get_mut(file_id) {
                active.flags.pause = true;
            }
            self.signal(*file_id);
        }
        if suspend_queued(&self.db, now_ms)? > 0 || !running.is_empty() {
            self.out.push(EngineOutput::Changed);
        }
        Ok(self.drain())
    }

    pub fn cancel(&mut self, file_id: i64, now_ms: i64) -> EngineResult<Vec<EngineOutput>> {
        let in_flight = self.active.contains_key(&file_id);
        let rel_path = get_file(&self.db, file_id)?.map(|file| file.rel_path);
        let flags = self.active.get_mut(&file_id).map(|active| &mut active.flags);
        cancel_file(&self.db, &self.volume, file_id, flags, now_ms)?;
        self.hold.forget(file_id as f64);
        if in_flight {
            // Un transfert en vol posera son statut lui-même en se terminant.
            self.signal(file_id);
        } else {
            // Les pièces d'un allégé pris en direct partent avec lui.
            if let Some(target) = rel_path.and_then(|rel| safe_join(&self.volume, &rel).ok()) {
                discard_work(self.volume.files.as_ref(), &target);
            }
            self.out.push(EngineOutput::Changed);
            self.update_activity()?;
        }
        Ok(self.drain())
    }
}
