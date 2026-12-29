//! La fin d'un fichier Allégé : son index se lit (`light_index`), la plateforme n'en refait un que s'il le faut, et le
//! moteur juge ce qu'elle a écrit. Suite de `attempt.rs`.

use super::attempt::Stage;
use super::end::{FinalizeVerdict, begin_finalize, conclude_finalize};
use super::engine::OfflineEngine;
use super::engine_types::EngineOutput;
use super::error::EngineResult;
use super::light_index::{self, LightIndex};
use super::rows::{OfflineFile, OfflineVariant};
use super::transfer::TransferEnd;

impl OfflineEngine {
    /// Un fichier Allégé est arrivé : son index dit s'il se lit tel quel, s'il est amputé, ou si la plateforme doit
    /// en refaire un (elle seule sait remuxer).
    pub(super) fn finalize(&mut self, file: &OfflineFile, final_size: i64, now_ms: i64) -> EngineResult<()> {
        let target = begin_finalize(&self.db, &self.volume, file.id, &file.rel_path, final_size, now_ms)?;
        if let Some(active) = self.active.get_mut(&file.id) {
            active.stage = Stage::Finalizing {
                target: target.clone(),
                final_size,
            };
        }
        let files = self.volume.files.clone();
        let verdict = match light_index::read(files.as_ref(), &target) {
            LightIndex::Missing => Some(FinalizeVerdict::Unusable),
            LightIndex::Whole => {
                light_index::promote_hevc(files.as_ref(), &target);
                Some(FinalizeVerdict::Ok)
            }
            LightIndex::Fragmented => None,
        };
        if let Some(verdict) = verdict {
            return self.conclude(file.id, &target, final_size, verdict, now_ms);
        }
        // Un remux tué en route a pu laisser le sien.
        let remuxed = light_index::remuxed_path(&target);
        let _ = files.remove(&remuxed);
        self.out.push(EngineOutput::Finalize {
            file_id: file.id,
            path: target,
            remuxed,
            variant: file.variant,
            rel_path: file.rel_path.clone(),
        });
        Ok(())
    }

    /// La finalisation est jugée : la fin s'écrit.
    pub(super) fn conclude(
        &mut self,
        file_id: i64,
        target: &str,
        final_size: i64,
        verdict: FinalizeVerdict,
        now_ms: i64,
    ) -> EngineResult<()> {
        let end = conclude_finalize(&self.db, &self.volume, file_id, target, final_size, verdict, now_ms)?;
        self.settle_and_finish(file_id, end, now_ms)
    }

    /// Le média est arrivé (ou non) : un Allégé complet passe par le remux.
    pub(super) fn after_media(&mut self, file: &OfflineFile, end: TransferEnd, now_ms: i64) -> EngineResult<()> {
        if let TransferEnd::Complete { final_size } = end
            && file.variant == OfflineVariant::Light
            && self.limits.finalizes_light
        {
            return self.finalize(file, final_size, now_ms);
        }
        self.settle_and_finish(file.id, end, now_ms)
    }
}
