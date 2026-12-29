//! Les fichiers Allégés arrivés AVANT que la finalisation sache poser `hvc1` : sur l'iPhone, ils ont le son et pas l'image.
//! Les reprendre coûterait des centaines de mégaoctets pour quatre octets. Une passe suffit, sans réseau, une seule fois
//! dans la vie de l'installation : ceux d'après sortent déjà promus (`engine/light_index.rs`).

use super::local::with_base;
use crate::context::CoreContext;
use crate::offline::engine::db::{setting_get, setting_set};
use crate::offline::engine::light_index::promote_hevc;
use crate::offline::engine::paths::safe_join;
use crate::offline::rules::connectivity::OfflineSystem;
use crate::offline::state::OfflineState;

/// ⚠️ La clé des appareils d'aujourd'hui, dans la base : elle ne se renomme pas. Posée : c'est fait.
const DONE_KEY: &str = "hevc_tag_repair";

/// Seul l'Allégé sort d'un MP4 fabriqué par Jellyfin ; l'Original est le fichier du serveur, tel quel.
const LIGHT_FILMS: &str =
    "SELECT rel_path FROM files WHERE status = 'complete' AND variant = 'light' AND rel_path LIKE '%.mp4'";

/// Un film à la fois : le moteur reste libre entre deux.
pub(super) fn run(context: &CoreContext) {
    let here = context.read_state(|state: &OfflineState| state.device.system() == Some(OfflineSystem::Ios));
    if !here {
        return;
    }
    let films: Option<Vec<String>> = with_base(context, |opened| {
        let db = opened.engine.db();
        if setting_get(db, DONE_KEY).ok().flatten().is_some() {
            return Ok(None);
        }
        let read = db.prepare(LIGHT_FILMS).and_then(|mut statement| {
            let rows = statement.query_map([], |row| row.get(0))?;
            rows.collect()
        });
        Ok(read.ok())
    })
    .ok()
    .flatten();
    let Some(films) = films else { return };
    let task = context.clone();
    context.tasks.spawn(async move {
        for film in films {
            let _ = with_base(&task, |opened| {
                if let Ok(target) = safe_join(&opened.volume, &film) {
                    promote_hevc(opened.volume.files.as_ref(), &target);
                }
                Ok(())
            });
            task.timers.wait(0).await;
        }
        let _ = with_base(&task, |opened| {
            let _ = setting_set(opened.engine.db(), DONE_KEY, "1");
            Ok(())
        });
    });
}
