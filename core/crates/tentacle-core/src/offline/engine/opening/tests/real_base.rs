//! La montée d'une VRAIE base, prise d'un téléphone (jamais dans le dépôt : elle porte des titres).
//!
//! `TENTACLE_REAL_BASE=<dossier Documents/offline> cargo test -p tentacle-core real_base -- --ignored --nocapture`
//! Le dossier est MONTÉ sur place : donner une copie.

use std::rc::Rc;

use super::kit::{NOW, as_v11, rows_of, stored_rows};
use crate::offline::engine::db::user_version;
use crate::offline::engine::files::{StdFiles, Volume};
use crate::offline::engine::opening::{OpenPlace, open_at};

#[test]
#[ignore = "demande une base prise d'un téléphone"]
fn a_real_base_climbs_row_for_row() {
    let Ok(root) = std::env::var("TENTACLE_REAL_BASE") else {
        panic!("TENTACLE_REAL_BASE : le dossier `offline` d'un téléphone");
    };
    let path = std::path::Path::new(&root).join("tentacle-offline.db");
    // Lue sur une copie : un disque plein ne laisse même pas ouvrir la base pour la comparer.
    let aside = std::env::temp_dir().join(format!("tentacle-real-base-{}", std::process::id()));
    std::fs::create_dir_all(&aside).expect("un dossier à côté");
    for entry in std::fs::read_dir(&root).expect("le dossier").flatten() {
        if entry.path().is_file() && entry.file_name().to_string_lossy().starts_with("tentacle-offline.db") {
            std::fs::copy(entry.path(), aside.join(entry.file_name())).expect("la copie");
        }
    }
    let before = stored_rows(&aside.join("tentacle-offline.db"));
    let _ = std::fs::remove_dir_all(&aside);
    let volume = Volume {
        files: Rc::new(StdFiles),
        root: root.clone(),
    };
    let place = OpenPlace {
        path: &path.to_string_lossy(),
        volume: &volume,
        account: None,
        now_ms: NOW,
    };
    let (base, report) = open_at(&place).expect("la base s'ouvre");
    println!("{report:?}");
    if report.climb_deferred {
        assert_eq!(rows_of(&base), before);
        println!(
            "disque plein : la base reste au palier {:?}, ligne pour ligne",
            user_version(&base).ok()
        );
        return;
    }
    assert!(!report.rebuilt);
    let after = as_v11(rows_of(&base));
    for (table, rows) in &before {
        println!(
            "{table:<20} {:>5} lignes avant, {:>5} après",
            rows.len(),
            after[table].len()
        );
    }
    assert_eq!(after, before);
    assert_eq!(user_version(&base).ok(), Some(12));
}
