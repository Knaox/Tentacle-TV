//! Les MIGRATIONS de la base locale — par DOMAINE : chaque axe pose les
//! siennes dans son dossier, le cœur les rassemble et les joue au démarrage.
//!
//! ```ignore
//! // library/migrations.rs
//! pub const MIGRATIONS: DomainMigrations = DomainMigrations {
//!     domain: "library",
//!     migrations: &[
//!         Migration { version: 1, name: "items_cache", sql: include_str!("migrations/0001_items_cache.sql") },
//!         Migration { version: 2, name: "search_index", sql: include_str!("migrations/0002_search_index.sql") },
//!     ],
//! };
//! ```
//!
//! Les règles, que `problems` vérifie :
//! - les versions d'un domaine vont de 1 en 1, sans trou ;
//! - une table ou un index créé porte le PRÉFIXE de son domaine
//!   (`library_items`) : sept axes écrivent dans la même base ;
//! - les dates sont des entiers, en millisecondes UTC — jamais du texte,
//!   jamais `CURRENT_TIMESTAMP` (la règle de la base du serveur) ;
//! - une migration JOUÉE ne se retouche plus : un changement se fait par la
//!   suivante. La base retient l'empreinte de ce qu'elle a joué.
//!
//! Sur l'Apple TV la base est un CACHE (le système peut la vider) : une
//! migration n'y garde rien qui ne se reconstruise.

use rusqlite::{Connection, params};

/// Une migration : du SQL joué une fois, dans une transaction.
#[derive(Clone, Copy, Debug)]
pub struct Migration {
    /// Son rang dans le domaine : 1, 2, 3…
    pub version: u32,
    /// Ce qu'elle fait, en quelques mots (`items_cache`).
    pub name: &'static str,
    pub sql: &'static str,
}

/// Les migrations d'un domaine, dans l'ordre.
#[derive(Clone, Copy, Debug)]
pub struct DomainMigrations {
    /// Le nom du domaine : c'est aussi le préfixe de ses tables.
    pub domain: &'static str,
    pub migrations: &'static [Migration],
}

/// Le socle : la table de réglages du cœur.
const CORE: DomainMigrations = DomainMigrations {
    domain: "core",
    migrations: &[Migration {
        version: 1,
        name: "meta",
        sql: "CREATE TABLE core_meta (key TEXT PRIMARY KEY, value TEXT NOT NULL) STRICT;",
    }],
};

/// Toutes les migrations du cœur : une ligne par domaine, ajoutée ici quand
/// le domaine pose son `MIGRATIONS`.
pub fn registry() -> Vec<&'static DomainMigrations> {
    vec![
        &CORE,
        &crate::discovery::MIGRATIONS,
        &crate::octave::shuffle_memory::MIGRATIONS,
        &crate::session::launch_mirror::MIGRATIONS,
        &crate::extensions::pages::kept::MIGRATIONS,
        &crate::appearance::MIGRATIONS,
        &crate::library::reel::memory::MIGRATIONS,
        &crate::library::wall::kept::MIGRATIONS,
        &crate::freshness::pages_shelf::MIGRATIONS,
    ]
}

/// Pourquoi la base n'a pas pu être mise à niveau. Sans message de SQLite :
/// il peut porter un chemin de l'appareil.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MigrationError {
    /// La table de suivi n'a pas pu être lue ou écrite.
    Tracking,
    /// Cette migration a échoué ; rien d'elle n'est resté.
    Failed { domain: &'static str, version: u32 },
    /// Cette migration, déjà jouée, n'est plus celle du code.
    Changed { domain: &'static str, version: u32 },
    /// La base a été ouverte par un cœur plus RÉCENT que celui-ci.
    Newer { domain: &'static str },
}

const TRACKING_TABLE: &str = "CREATE TABLE IF NOT EXISTS core_migrations (
    domain TEXT NOT NULL,
    version INTEGER NOT NULL,
    name TEXT NOT NULL,
    checksum TEXT NOT NULL,
    applied_at INTEGER NOT NULL,
    PRIMARY KEY (domain, version)
) STRICT;";

/// Joue ce qui manque, domaine par domaine, version par version. Rend le
/// nombre de migrations jouées. `now_ms` : l'heure de l'hôte (ms UTC).
pub fn migrate(connection: &Connection, domains: &[&DomainMigrations], now_ms: i64) -> Result<u32, MigrationError> {
    connection
        .execute_batch(TRACKING_TABLE)
        .map_err(|_| MigrationError::Tracking)?;
    let mut applied = 0;
    for domain in domains {
        let known = domain.migrations.len() as u32;
        let newest: Option<u32> = connection
            .query_row(
                "SELECT MAX(version) FROM core_migrations WHERE domain = ?1",
                params![domain.domain],
                |row| row.get(0),
            )
            .map_err(|_| MigrationError::Tracking)?;
        if newest.is_some_and(|newest| newest > known) {
            return Err(MigrationError::Newer { domain: domain.domain });
        }
        for migration in domain.migrations {
            if apply(connection, domain.domain, migration, now_ms)? {
                applied += 1;
            }
        }
    }
    Ok(applied)
}

/// Joue une migration si elle ne l'a pas été ; vrai si elle vient de l'être.
fn apply(
    connection: &Connection,
    domain: &'static str,
    migration: &Migration,
    now_ms: i64,
) -> Result<bool, MigrationError> {
    let version = migration.version;
    let checksum = checksum(migration.sql);
    let recorded: Option<String> = connection
        .query_row(
            "SELECT checksum FROM core_migrations WHERE domain = ?1 AND version = ?2",
            params![domain, version],
            |row| row.get(0),
        )
        .map(Some)
        .or_else(|error| match error {
            rusqlite::Error::QueryReturnedNoRows => Ok(None),
            other => Err(other),
        })
        .map_err(|_| MigrationError::Tracking)?;
    if let Some(recorded) = recorded {
        return if recorded == checksum {
            Ok(false)
        } else {
            Err(MigrationError::Changed { domain, version })
        };
    }
    // Tout ou rien : la migration et sa trace dans la même transaction.
    let transaction = connection
        .unchecked_transaction()
        .map_err(|_| MigrationError::Tracking)?;
    transaction
        .execute_batch(migration.sql)
        .map_err(|_| MigrationError::Failed { domain, version })?;
    transaction
        .execute(
            "INSERT INTO core_migrations (domain, version, name, checksum, applied_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![domain, version, migration.name, checksum, now_ms],
        )
        .map_err(|_| MigrationError::Tracking)?;
    transaction
        .commit()
        .map_err(|_| MigrationError::Failed { domain, version })?;
    Ok(true)
}

/// L'empreinte d'une migration (FNV-1a, 64 bits) : de quoi voir qu'un SQL
/// déjà joué a été retouché.
fn checksum(sql: &str) -> String {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for byte in sql.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

/// Ce qu'une liste de migrations a de mal formé ; vide : tout va bien. Le
/// test du registre s'en sert, et un domaine peut y passer les siennes.
pub fn problems(domains: &[&DomainMigrations]) -> Vec<String> {
    let mut problems = Vec::new();
    for (index, domain) in domains.iter().enumerate() {
        let name = domain.domain;
        if domains[..index].iter().any(|earlier| earlier.domain == name) {
            problems.push(format!("le domaine « {name} » est déclaré deux fois"));
        }
        for (position, migration) in domain.migrations.iter().enumerate() {
            let label = format!("{name} n° {}", migration.version);
            if migration.version != position as u32 + 1 {
                problems.push(format!(
                    "{label} : les versions vont de 1 en 1 (attendu {})",
                    position + 1
                ));
            }
            if migration.name.is_empty() || migration.sql.trim().is_empty() {
                problems.push(format!("{label} : un nom et du SQL sont exigés"));
            }
            let upper = migration.sql.to_ascii_uppercase();
            if ["CURRENT_TIMESTAMP", "CURRENT_DATE", "CURRENT_TIME"]
                .iter()
                .any(|forbidden| upper.contains(forbidden))
            {
                problems.push(format!(
                    "{label} : les dates sont des entiers en millisecondes UTC, jamais CURRENT_TIMESTAMP"
                ));
            }
            for created in created_names(migration.sql) {
                if !created.starts_with(&format!("{name}_")) {
                    problems.push(format!("{label} : « {created} » doit porter le préfixe « {name}_ »"));
                }
            }
        }
    }
    problems
}

/// Les noms des tables, index, vues et déclencheurs qu'un SQL crée.
fn created_names(sql: &str) -> Vec<String> {
    let words: Vec<&str> = sql
        .split(|c: char| c.is_whitespace() || c == '(' || c == ';')
        .filter(|word| !word.is_empty())
        .collect();
    let mut names = Vec::new();
    for (index, word) in words.iter().enumerate() {
        if !word.eq_ignore_ascii_case("CREATE") {
            continue;
        }
        // CREATE [UNIQUE|VIRTUAL|TEMP…] TABLE|INDEX|VIEW|TRIGGER [IF NOT EXISTS] nom
        let mut rest = words[index + 1..].iter().skip_while(|next| {
            !["TABLE", "INDEX", "VIEW", "TRIGGER"]
                .iter()
                .any(|kind| next.eq_ignore_ascii_case(kind))
        });
        rest.next();
        let name = rest.find(|next| {
            !["IF", "NOT", "EXISTS"]
                .iter()
                .any(|skip| next.eq_ignore_ascii_case(skip))
        });
        if let Some(name) = name {
            names.push(name.trim_matches(['"', '`', '[', ']']).to_owned());
        }
    }
    names
}
