//! Les aides communes des scénarios rejoués — le pendant de `spec()`,
//! `countRows` et `markWatched` de `core/testkit.ts` (offline-core), aux
//! mêmes valeurs, pour que les deux suites se comparent d'un coup d'œil.

use rusqlite::{Connection, params};

use crate::offline::engine::rows::OfflineVariant;
use crate::offline::engine::store::{ClaimOutcome, ClaimSpec, FileIdentity, claim_or_create_file};

/// Un claim par défaut : le compte `u`, l'Original de `item1`.
pub fn spec() -> ClaimSpec {
    ClaimSpec {
        identity: FileIdentity {
            item_id: "item1".to_owned(),
            media_source_id: "ms1".to_owned(),
            variant: OfflineVariant::Original,
            preset: None,
        },
        user_id: "u".to_owned(),
        rel_path: "media/item1/original-ms1.mkv".to_owned(),
        expected_size: Some(4),
        auto_delete_after_watch: false,
        now_ms: 1_000,
    }
}

/// Le même fichier, gardé par un autre compte.
pub fn spec_of(user_id: &str) -> ClaimSpec {
    ClaimSpec {
        user_id: user_id.to_owned(),
        ..spec()
    }
}

/// L'Original d'un autre titre, sans taille annoncée, daté.
pub fn original_spec(item_id: &str, now_ms: i64) -> ClaimSpec {
    ClaimSpec {
        identity: FileIdentity {
            item_id: item_id.to_owned(),
            ..spec().identity
        },
        rel_path: format!("media/{item_id}/original-ms1.mkv"),
        expected_size: None,
        now_ms,
        ..spec()
    }
}

/// L'Allégé `p720` d'un titre.
pub fn light_spec(item_id: &str, media_source_id: &str) -> ClaimSpec {
    ClaimSpec {
        identity: FileIdentity {
            item_id: item_id.to_owned(),
            media_source_id: media_source_id.to_owned(),
            variant: OfflineVariant::Light,
            preset: Some("p720".to_owned()),
        },
        rel_path: format!("media/{item_id}/light-{media_source_id}-p720.mp4"),
        ..spec()
    }
}

pub fn claim(db: &Connection, spec: &ClaimSpec) -> ClaimOutcome {
    claim_or_create_file(db, spec).expect("la mise en file passe")
}

/// Le claim par défaut ; rend l'identifiant du fichier.
pub fn one_claim(db: &Connection) -> i64 {
    claim(db, &spec()).file_id
}

/// Nombre de lignes d'une table.
pub fn count_rows(db: &Connection, table: &str) -> i64 {
    db.query_row(&format!("SELECT COUNT(*) AS n FROM {table}"), [], |row| row.get(0))
        .expect("le compte")
}

/// Marque le titre comme vu — plusieurs invariants en dépendent.
pub fn mark_watched(db: &Connection, user_id: &str, item_id: &str) {
    db.execute(
        "INSERT INTO playback_state (jellyfin_user_id, item_id, position_ticks, played, updated_at)
     VALUES (?, ?, 0, 1, 1)",
        params![user_id, item_id],
    )
    .expect("la progression");
}
