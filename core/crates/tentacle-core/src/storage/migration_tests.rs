//! Les migrations, éprouvées sur une base en mémoire.

use rusqlite::Connection;

use super::migrations::*;

const NOW: i64 = 1_794_441_600_000;

const LIBRARY_V1: DomainMigrations = DomainMigrations {
    domain: "library",
    migrations: &[Migration {
        version: 1,
        name: "items",
        sql: "CREATE TABLE library_items (id TEXT PRIMARY KEY, seen_at INTEGER NOT NULL) STRICT;
              CREATE INDEX library_items_seen ON library_items (seen_at);",
    }],
};

const LIBRARY_V2: DomainMigrations = DomainMigrations {
    domain: "library",
    migrations: &[
        LIBRARY_V1.migrations[0],
        Migration {
            version: 2,
            name: "favorite",
            sql: "ALTER TABLE library_items ADD COLUMN favorite INTEGER NOT NULL DEFAULT 0;",
        },
    ],
};

fn tables(connection: &Connection) -> Vec<String> {
    let mut statement = connection
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name")
        .unwrap();
    statement
        .query_map([], |row| row.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

#[test]
fn what_is_missing_is_played_once_and_dated_in_milliseconds() {
    let connection = Connection::open_in_memory().unwrap();
    assert_eq!(migrate(&connection, &[&LIBRARY_V1], NOW), Ok(1));
    assert_eq!(tables(&connection), vec!["core_migrations", "library_items"]);
    // Rejouer ne refait rien ; une version de plus ne joue qu'elle.
    assert_eq!(migrate(&connection, &[&LIBRARY_V1], NOW), Ok(0));
    assert_eq!(migrate(&connection, &[&LIBRARY_V2], NOW + 5), Ok(1));
    let dated: Vec<(u32, i64)> = connection
        .prepare("SELECT version, applied_at FROM core_migrations ORDER BY version")
        .unwrap()
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(dated, vec![(1, NOW), (2, NOW + 5)]);
}

#[test]
fn a_failing_migration_leaves_nothing_behind() {
    let broken = DomainMigrations {
        domain: "octave",
        migrations: &[Migration {
            version: 1,
            name: "queue",
            sql: "CREATE TABLE octave_queue (id TEXT PRIMARY KEY) STRICT; CREATE TABLE octave_queue (encore TEXT);",
        }],
    };
    let connection = Connection::open_in_memory().unwrap();
    assert_eq!(
        migrate(&connection, &[&broken], NOW),
        Err(MigrationError::Failed {
            domain: "octave",
            version: 1
        })
    );
    assert_eq!(tables(&connection), vec!["core_migrations"], "tout ou rien");
}

#[test]
fn a_played_migration_that_changed_and_a_newer_base_are_refused() {
    let connection = Connection::open_in_memory().unwrap();
    migrate(&connection, &[&LIBRARY_V2], NOW).unwrap();
    // La base connaît une version 2 que ce code n'a pas : un cœur plus récent l'a ouverte.
    assert_eq!(
        migrate(&connection, &[&RETOUCHED_V1], NOW),
        Err(MigrationError::Newer { domain: "library" })
    );
    // La version 1, déjà jouée, n'est plus celle du code.
    assert_eq!(
        migrate(&connection, &[&RETOUCHED_V2], NOW),
        Err(MigrationError::Changed {
            domain: "library",
            version: 1
        })
    );
}

const RETOUCHED_SQL: &str = "CREATE TABLE library_items (id TEXT PRIMARY KEY) STRICT;";

const RETOUCHED_V1: DomainMigrations = DomainMigrations {
    domain: "library",
    migrations: &[Migration {
        version: 1,
        name: "items",
        sql: RETOUCHED_SQL,
    }],
};

const RETOUCHED_V2: DomainMigrations = DomainMigrations {
    domain: "library",
    migrations: &[
        Migration {
            version: 1,
            name: "items",
            sql: RETOUCHED_SQL,
        },
        LIBRARY_V2.migrations[1],
    ],
};

#[test]
fn the_registry_is_well_formed() {
    assert_eq!(problems(&registry()), Vec::<String>::new());
    assert_eq!(problems(&[&LIBRARY_V2]), Vec::<String>::new());
}

#[test]
fn a_malformed_declaration_is_named() {
    let bad = DomainMigrations {
        domain: "library",
        migrations: &[
            Migration {
                version: 2,
                name: "saut",
                sql: "CREATE TABLE library_ok (id TEXT) STRICT;",
            },
            Migration {
                version: 2,
                name: "sans_prefixe",
                sql: "CREATE TABLE IF NOT EXISTS items (id TEXT); CREATE UNIQUE INDEX \"idx\" ON items (id);",
            },
            Migration {
                version: 3,
                name: "date_en_texte",
                sql: "CREATE TABLE library_dates (seen TEXT DEFAULT current_timestamp);",
            },
            Migration {
                version: 4,
                name: "",
                sql: " ",
            },
        ],
    };
    let found = problems(&[&bad, &bad]);
    for expected in [
        "déclaré deux fois",
        "attendu 1",
        "« items » doit porter le préfixe",
        "« idx » doit porter le préfixe",
        "jamais CURRENT_TIMESTAMP",
        "un nom et du SQL sont exigés",
    ] {
        assert!(
            found.iter().any(|problem| problem.contains(expected)),
            "{expected} — {found:?}"
        );
    }
}
