//! L'INSTANTANÉ de « Reprendre » (vague 4I, I-12) : chaque fois que Tentacle montre « Reprendre »
//! EN LIGNE (`home::resume` : la rangée de l'accueil, la recherche, la resynchronisation), la liste
//! qu'il montre — un épisode par série — est rangée dans la base locale, pour le compte de
//! l'appareil. Hors ligne, « Reprendre » n'en sort pas (`pick_resume_entries_since`) : seulement ce
//! que l'en ligne montrait, plus ce que l'appareil a lu depuis. La progression, elle, suit la
//! resynchronisation (`reconcile` : le plus récent l'emporte).
//!
//! Rangé dans la table `settings` (clé `resume_snapshot:<compte>`) : aucun palier de schéma.

use crate::context::CoreContext;
use crate::jellyfin::models::MediaItem;
use crate::offline::engine::db::{setting_get, setting_set};
use crate::offline::rules::catalog::{OfflineCatalogEntry, OfflineResumeSnapshot, pick_resume_entries_since};
use crate::offline::runtime::local::{viewer, with_base};

fn key(user_id: &str) -> String {
    format!("resume_snapshot:{user_id}")
}

/// Range ce que « Reprendre » montre EN LIGNE à `user_id` — seulement le compte qui voit le hors
/// ligne (jamais un profil), seulement si le moteur est ouvert. Au mieux : un échec ne dit rien.
pub fn remember(context: &CoreContext, user_id: &str, items: &[MediaItem]) {
    if viewer(context).ok().flatten().as_deref() != Some(user_id) {
        return;
    }
    #[allow(clippy::cast_precision_loss)]
    let snapshot = OfflineResumeSnapshot {
        taken_at: context.now_ms() as f64,
        ids: items.iter().map(|item| item.id.clone()).collect(),
    };
    let Ok(json) = serde_json::to_string(&snapshot) else {
        return;
    };
    let _ = with_base(context, |opened| {
        let _ = setting_set(opened.engine.db(), &key(user_id), &json);
        Ok(())
    });
}

/// L'instantané du compte qui voit le hors ligne ; `None` : jamais pris, ou illisible.
pub fn read(context: &CoreContext) -> Option<OfflineResumeSnapshot> {
    let user_id = viewer(context).ok().flatten()?;
    let json = with_base(context, |opened| {
        Ok(setting_get(opened.engine.db(), &key(&user_id)).ok().flatten())
    })
    .ok()
    .flatten()?;
    serde_json::from_str(&json).ok()
}

/// Reprend l'instantané EN LIGNE (`home::resume` le range) ; vrai si le compte de l'appareil est en
/// ligne et que le serveur a répondu. Hors ligne, pendant un profil, moteur fermé : rien ne part.
pub async fn refresh(context: &CoreContext) -> bool {
    if crate::connectivity::offline_now(context) || viewer(context).ok().flatten().is_none() {
        return false;
    }
    let Ok(remote) = crate::library::remote::fetch::Remote::open(context) else {
        return false;
    };
    crate::library::remote::home::resume(&remote).await.is_ok()
}

/// « Reprendre » hors ligne pour la page du hors ligne (`highlights`, `resume`).
pub fn pick(context: &CoreContext, entries: &[OfflineCatalogEntry], max: f64) -> Vec<OfflineCatalogEntry> {
    pick_resume_entries_since(entries, read(context).as_ref(), max)
}

#[cfg(test)]
mod tests {
    use crate::offline::rules::catalog::{OfflineCatalogEntry, OfflineResumeSnapshot, pick_resume_entries_since};

    fn entry(id: &str, series: Option<&str>, position: f64, last_played_at: f64) -> OfflineCatalogEntry {
        OfflineCatalogEntry {
            item_id: id.to_owned(),
            status: "complete".to_owned(),
            kind: Some(if series.is_some() { "episode" } else { "movie" }.to_owned()),
            series_id: series.map(str::to_owned),
            series_name: series.map(str::to_owned),
            title: Some(id.to_owned()),
            position_ticks: position,
            last_played_at: Some(last_played_at),
            created_at: 1.0,
            ..OfflineCatalogEntry::default()
        }
    }

    fn ids(entries: &[OfflineCatalogEntry]) -> Vec<&str> {
        entries.iter().map(|entry| entry.item_id.as_str()).collect()
    }

    /// Brooklyn Nine-Nine : S1E1 entamé il y a longtemps, S1E2 en cours, un film entamé que Tentacle
    /// ne montrait plus. En ligne, « Reprendre » montrait S1E2 seul : hors ligne aussi.
    fn damien() -> Vec<OfflineCatalogEntry> {
        vec![
            entry("b99-s1e1", Some("b99"), 5_000.0, 1_000.0),
            entry("b99-s1e2", Some("b99"), 9_000.0, 2_000.0),
            entry("film", None, 1_000.0, 500.0),
        ]
    }

    #[test]
    fn hors_ligne_reprendre_montre_ce_que_l_en_ligne_montrait() {
        let snapshot = OfflineResumeSnapshot {
            taken_at: 3_000.0,
            ids: vec!["b99-s1e2".to_owned()],
        };
        assert_eq!(
            ids(&pick_resume_entries_since(&damien(), Some(&snapshot), 12.0)),
            ["b99-s1e2"]
        );
    }

    #[test]
    fn ce_que_l_appareil_lit_apres_l_instantane_entre_un_par_serie() {
        let snapshot = OfflineResumeSnapshot {
            taken_at: 3_000.0,
            ids: vec!["b99-s1e2".to_owned()],
        };
        let mut entries = damien();
        // Lu hors ligne APRÈS l'instantané : S1E3 remplace S1E2 (une série, une entrée), le film revient.
        entries.push(entry("b99-s1e3", Some("b99"), 2_000.0, 4_000.0));
        entries[2].last_played_at = Some(5_000.0);
        assert_eq!(
            ids(&pick_resume_entries_since(&entries, Some(&snapshot), 12.0)),
            ["film", "b99-s1e3"]
        );
        // Vu en entier : il quitte « Reprendre ».
        entries[3].played = true;
        assert_eq!(
            ids(&pick_resume_entries_since(&entries, Some(&snapshot), 12.0)),
            ["film", "b99-s1e2"]
        );
    }

    #[test]
    fn sans_instantane_un_episode_par_serie_comme_en_ligne() {
        assert_eq!(
            ids(&pick_resume_entries_since(&damien(), None, 12.0)),
            ["b99-s1e2", "film"]
        );
        assert_eq!(ids(&pick_resume_entries_since(&damien(), None, 1.0)), ["b99-s1e2"]);
    }
}
