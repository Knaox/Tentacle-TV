//! Schéma de la base locale du hors ligne, palier par palier.
//!
//! ⚠️ **Ces blocs sont FIGÉS.** Ce ne sont pas des tables neuves : ce sont
//! celles que chaque utilisateur a déjà, dans le même fichier
//! `tentacle-local.db` de son dossier de données (créé par l'app Tauri, puis
//! tenu par `packages/offline-core`). En changer un caractère, c'est rendre
//! invisibles les titres déjà gardés — ou faire diverger deux moteurs qui
//! lisent le même fichier.
//!
//! Recopiés octet pour octet de `packages/offline-core/src/core/schema.ts`
//! (la parité le vérifie : `core/parity/offline/engine.schema.cases.json`).
//! Une base existante est déjà à la dernière version : à l'ouverture, rien
//! ne s'exécute.

/// v1 — cache de session hors ligne et paramètres locaux.
const SCHEMA_V1: &str = r#"
CREATE TABLE IF NOT EXISTS session_cache (
  jellyfin_user_id TEXT PRIMARY KEY,
  profile_json     TEXT NOT NULL,
  policy_json      TEXT,
  cached_at        INTEGER NOT NULL,
  expires_at       INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS settings (
  key   TEXT PRIMARY KEY,
  value TEXT NOT NULL
);
"#;

/// v2 — les transferts : `files` (état PHYSIQUE, partagé entre comptes), `claims` (référence PAR compte), `item_meta`, `playback_state`, `report_queue`.
const SCHEMA_V2: &str = r#"
CREATE TABLE IF NOT EXISTS files (
  id               INTEGER PRIMARY KEY AUTOINCREMENT,
  item_id          TEXT NOT NULL,
  media_source_id  TEXT NOT NULL,
  variant          TEXT NOT NULL CHECK (variant IN ('original','light')),
  preset           TEXT,
  rel_path         TEXT NOT NULL,
  expected_size    INTEGER,
  bytes_done       INTEGER NOT NULL DEFAULT 0,
  status           TEXT NOT NULL DEFAULT 'queued'
                   CHECK (status IN ('queued','downloading','paused','complete','error','canceled')),
  error_code       TEXT,
  created_at       INTEGER NOT NULL,
  updated_at       INTEGER NOT NULL
);
CREATE UNIQUE INDEX IF NOT EXISTS files_identity
  ON files (item_id, media_source_id, variant, COALESCE(preset, ''));

CREATE TABLE IF NOT EXISTS claims (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  jellyfin_user_id TEXT NOT NULL,
  file_id INTEGER NOT NULL REFERENCES files(id) ON DELETE CASCADE,
  auto_delete_after_watch INTEGER NOT NULL DEFAULT 0,
  created_at INTEGER NOT NULL,
  UNIQUE (jellyfin_user_id, file_id)
);
CREATE INDEX IF NOT EXISTS claims_by_user ON claims (jellyfin_user_id);

CREATE TABLE IF NOT EXISTS item_meta (
  item_id TEXT PRIMARY KEY,
  kind TEXT NOT NULL CHECK (kind IN ('movie','episode')),
  series_id TEXT,
  season_id TEXT,
  library_id TEXT,
  runtime_ticks INTEGER,
  images_state TEXT,
  created_at INTEGER NOT NULL,
  updated_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS playback_state (
  jellyfin_user_id TEXT NOT NULL,
  item_id TEXT NOT NULL,
  position_ticks INTEGER NOT NULL DEFAULT 0,
  played INTEGER NOT NULL DEFAULT 0,
  updated_at INTEGER NOT NULL,
  PRIMARY KEY (jellyfin_user_id, item_id)
);

CREATE TABLE IF NOT EXISTS report_queue (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  jellyfin_user_id TEXT NOT NULL,
  item_id TEXT NOT NULL,
  position_ticks INTEGER NOT NULL,
  played INTEGER NOT NULL DEFAULT 0,
  occurred_at_utc INTEGER NOT NULL,
  synced INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS report_queue_pending ON report_queue (synced, jellyfin_user_id);
"#;

/// v3 — pause de l'utilisateur contre pause système ; titres dénormalisés.
const SCHEMA_V3: &str = r#"
ALTER TABLE files ADD COLUMN paused_by_user INTEGER NOT NULL DEFAULT 0;
ALTER TABLE item_meta ADD COLUMN title TEXT;
ALTER TABLE item_meta ADD COLUMN series_name TEXT;
"#;

/// v4 — mode Allégé : piste audio, sous-titre incrusté, side-cars.
const SCHEMA_V4: &str = r#"
ALTER TABLE files ADD COLUMN audio_stream_index INTEGER;
ALTER TABLE files ADD COLUMN burn_subtitle_index INTEGER;
ALTER TABLE files ADD COLUMN subtitles_json TEXT;
"#;

/// v5 — numéros de saison et d'épisode dénormalisés.
const SCHEMA_V5: &str = r#"
ALTER TABLE item_meta ADD COLUMN index_number INTEGER;
ALTER TABLE item_meta ADD COLUMN parent_index_number INTEGER;
"#;

/// v6 — version du CONTENU de la photo de fiche.
const SCHEMA_V6: &str = r#"
ALTER TABLE item_meta ADD COLUMN meta_version INTEGER NOT NULL DEFAULT 0;
"#;

/// v7 — suppression différée des vus.
const SCHEMA_V7: &str = r#"
ALTER TABLE claims ADD COLUMN auto_delete_delay_minutes INTEGER NOT NULL DEFAULT 0;
ALTER TABLE claims ADD COLUMN delete_scheduled_at INTEGER;
"#;

/// v8 — bibliothèque d'origine nommée.
const SCHEMA_V8: &str = r#"
ALTER TABLE item_meta ADD COLUMN library_name TEXT;
ALTER TABLE item_meta ADD COLUMN library_type TEXT;
"#;

/// v9 — la vie d'un transfert après un échec ; `phase` sans `CHECK`, exprès.
const SCHEMA_V9: &str = r#"
ALTER TABLE files ADD COLUMN retry_count   INTEGER NOT NULL DEFAULT 0;
ALTER TABLE files ADD COLUMN last_error_at INTEGER;
ALTER TABLE files ADD COLUMN next_retry_at INTEGER;
ALTER TABLE files ADD COLUMN phase         TEXT;
"#;

/// v10 — combien de side-cars sont RÉELLEMENT sur le disque.
const SCHEMA_V10: &str = r#"
ALTER TABLE files ADD COLUMN subtitles_done INTEGER;
"#;

/// v11 — la musique (Octave) dans le même moteur.
const SCHEMA_V11: &str = r#"
ALTER TABLE files ADD COLUMN source_path TEXT;

CREATE TABLE IF NOT EXISTS music_meta (
  item_id      TEXT PRIMARY KEY,
  track_key    TEXT NOT NULL,
  origin       TEXT NOT NULL,
  title        TEXT NOT NULL,
  artist       TEXT,
  album        TEXT,
  album_key    TEXT,
  disc_number  INTEGER,
  track_number INTEGER,
  duration_ms  INTEGER,
  artwork_path TEXT,
  cover_rel    TEXT,
  track_json   TEXT NOT NULL,
  created_at   INTEGER NOT NULL,
  updated_at   INTEGER NOT NULL
);
CREATE UNIQUE INDEX IF NOT EXISTS music_meta_track_key ON music_meta (track_key);

CREATE TABLE IF NOT EXISTS music_collections (
  jellyfin_user_id TEXT NOT NULL,
  collection_key   TEXT NOT NULL,
  kind             TEXT NOT NULL,
  title            TEXT NOT NULL,
  subtitle         TEXT,
  cover_item_id    TEXT,
  track_keys_json  TEXT NOT NULL,
  created_at       INTEGER NOT NULL,
  updated_at       INTEGER NOT NULL,
  PRIMARY KEY (jellyfin_user_id, collection_key)
);
"#;

/// v12 — « marquer NON VU » hors ligne (J-5) : un rapport qui dit au serveur, au retour, de
/// dé-marquer le titre (`DELETE …/PlayedItems/{id}`, le geste d'en ligne). Un rapport d'avant vaut 0.
const SCHEMA_V12: &str = r#"
ALTER TABLE report_queue ADD COLUMN unplayed INTEGER NOT NULL DEFAULT 0;
"#;

/// Les paliers, dans l'ordre. L'INDEX vaut la version : le palier 0 amène à
/// `user_version = 1`. Ajouter un palier, c'est pousser à la fin — jamais
/// réordonner.
pub const MIGRATIONS: [&str; 12] = [
    SCHEMA_V1, SCHEMA_V2, SCHEMA_V3, SCHEMA_V4, SCHEMA_V5, SCHEMA_V6, SCHEMA_V7, SCHEMA_V8, SCHEMA_V9, SCHEMA_V10,
    SCHEMA_V11, SCHEMA_V12,
];

/// À quoi se reconnaît un palier déjà appliqué : la première colonne qu'il ajoute. `None` : il ne fait
/// que des `CREATE … IF NOT EXISTS`, il se rejoue sans dommage.
pub const TIER_MARKS: [Option<(&str, &str)>; 12] = [
    None,
    None,
    Some(("files", "paused_by_user")),
    Some(("files", "audio_stream_index")),
    Some(("item_meta", "index_number")),
    Some(("item_meta", "meta_version")),
    Some(("claims", "auto_delete_delay_minutes")),
    Some(("item_meta", "library_name")),
    Some(("files", "retry_count")),
    Some(("files", "subtitles_done")),
    Some(("files", "source_path")),
    Some(("report_queue", "unplayed")),
];

/// La plus vieille base que ce code sait LIRE telle quelle, quand le disque plein remet la montée à
/// plus tard : celle de l'app mobile 1.40.1. Il n'y manque que le « non vu » en file (`report_queue.rs`).
pub const READABLE_VERSION: i64 = 11;

/// Version de schéma que ce code sait produire et lire.
pub const SCHEMA_VERSION: i64 = 12;
