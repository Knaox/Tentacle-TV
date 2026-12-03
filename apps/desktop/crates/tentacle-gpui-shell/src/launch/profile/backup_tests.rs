//! La sauvegarde des bases d'un profil : quand, quoi, et ce qui ne part jamais.

use std::path::{Path, PathBuf};

use super::{BACKUP_FOLDER, Marker, Opening, Plan, Reason, Refusal, copy, guard, plan, read_marker, stamp};

const SHARED: Option<Marker> = Some(Marker { shared: true });

struct Profile(PathBuf);

impl Drop for Profile {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Un faux profil : les bases de l'app installée, ses réglages, son coffre, un média.
fn profile(name: &str) -> Profile {
    let dir = std::env::temp_dir().join(format!("tentacle-backup-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("downloads/media/x")).expect("dossier");
    for (file, content) in [
        ("tentacle-local.db", "base v11"),
        ("tentacle-local.db-wal", "journal"),
        ("tentacle-store.json", "{}"),
        ("tentacle-vault.json", "{\"tentacle_token\":\"jeton-factice\"}"),
        ("downloads/media/x/film.mkv", "média"),
    ] {
        std::fs::write(dir.join(file), content).expect("fichier");
    }
    Profile(dir)
}

fn opening(shared: bool, base: Option<i64>, unix_secs: u64) -> Opening {
    Opening {
        shared,
        strict: shared,
        base,
        schema: 12,
        unix_secs,
    }
}

fn backups(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir.join(BACKUP_FOLDER))
        .map(|entries| {
            entries
                .flatten()
                .filter(|entry| entry.path().is_dir())
                .filter_map(|entry| entry.file_name().into_string().ok())
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

#[test]
fn the_plan_table() {
    let none = Plan {
        reason: None,
        newer: None,
    };
    let schema = |from| Plan {
        reason: Some(Reason::Schema { from, to: 12 }),
        newer: None,
    };
    let first = Plan {
        reason: Some(Reason::FirstShared),
        newer: None,
    };
    // (partagé, témoin, palier de la base) → plan, pour un binaire au palier 12.
    let table = [
        // Un profil à soi (essai, donné, app livrée) : seulement avant une montée de schéma.
        (false, None, None, none),
        (false, None, Some(12), none),
        (false, None, Some(11), schema(11)),
        (false, None, Some(0), schema(0)),
        (false, SHARED, Some(11), schema(11)),
        // La première ouverture partagée : toujours, base montante ou non, base absente comprise.
        (true, None, Some(11), first),
        (true, None, Some(12), first),
        (true, None, None, first),
        (true, Some(Marker { shared: false }), Some(12), first),
        // Les suivantes : comme tout profil.
        (true, SHARED, Some(12), none),
        (true, SHARED, Some(11), schema(11)),
        (true, SHARED, None, none),
    ];
    for (shared, marker, base, expected) in table {
        assert_eq!(plan(shared, marker, base, 12), expected, "{shared} {marker:?} {base:?}");
    }
    // Une base plus récente que ce binaire : dite, jamais « montée ».
    let newer = plan(true, SHARED, Some(13), 12);
    assert_eq!((newer.reason, newer.newer), (None, Some(13)));
}

#[test]
fn the_stamp_is_a_utc_date_that_sorts() {
    assert_eq!(stamp(0), "19700101-000000");
    assert_eq!(stamp(951_782_400), "20000229-000000");
    assert_eq!(stamp(1_796_307_330), "20261203-141530");
    assert!(stamp(1_796_307_330) < stamp(1_796_307_331));
}

#[test]
fn the_first_shared_opening_saves_the_bases_never_the_vault_nor_the_media() {
    let profile = profile("premiere");
    let dir = &profile.0;
    let saved = guard(dir, opening(true, Some(11), 1_796_307_330))
        .expect("pas de refus")
        .expect("une sauvegarde");
    assert_eq!(
        saved,
        dir.join(BACKUP_FOLDER)
            .join("20261203-141530-premiere-ouverture-partagee")
    );
    for file in ["tentacle-local.db", "tentacle-local.db-wal", "tentacle-store.json"] {
        assert_eq!(
            std::fs::read(saved.join(file)).expect("copie"),
            std::fs::read(dir.join(file)).expect("origine"),
            "{file}"
        );
    }
    assert!(saved.join("RESTAURER.txt").is_file());
    assert!(
        !saved.join("tentacle-vault.json").exists(),
        "un jeton ne se multiplie pas"
    );
    assert!(!saved.join("downloads").exists());
    assert_eq!(
        std::fs::read_to_string(dir.join("tentacle-local.db")).unwrap(),
        "base v11"
    );
    assert_eq!(read_marker(dir), SHARED);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = |path: &Path| std::fs::metadata(path).expect("droits").permissions().mode() & 0o777;
        assert_eq!(mode(&saved.join("tentacle-local.db")), 0o600);
        assert_eq!(mode(&dir.join(BACKUP_FOLDER)), 0o700);
    }
    // Le lancement suivant, base montée : plus rien.
    assert_eq!(
        guard(dir, opening(true, Some(12), 1_796_307_400)).expect("pas de refus"),
        None
    );
    assert_eq!(backups(dir).len(), 1);
}

#[test]
fn a_schema_rise_is_saved_in_any_profile_and_old_ones_are_pruned() {
    let profile = profile("montee");
    let dir = &profile.0;
    guard(dir, opening(true, Some(11), 1_000)).expect("première");
    for round in 0..7_u64 {
        let saved = guard(dir, opening(round % 2 == 0, Some(11), 2_000 + round)).expect("pas de refus");
        assert!(
            saved.is_some_and(|path| path.to_string_lossy().ends_with("-schema-v11-vers-v12")),
            "tour {round}"
        );
    }
    let names = backups(dir);
    assert_eq!(names.len(), 6, "la première, et les cinq dernières montées : {names:?}");
    assert!(names[0].ends_with("-premiere-ouverture-partagee"), "jamais purgée");
    assert_eq!(names[1], format!("{}-schema-v11-vers-v12", stamp(2_002)));
}

#[test]
fn an_empty_profile_has_nothing_to_save_but_remembers_the_shared_opening() {
    let dir = std::env::temp_dir().join(format!("tentacle-backup-vide-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(guard(&dir, opening(false, None, 5)).expect("pas de refus"), None);
    assert!(!dir.exists(), "un profil à soi sans base : rien n'est écrit");
    assert_eq!(guard(&dir, opening(true, None, 5)).expect("pas de refus"), None);
    assert_eq!(read_marker(&dir), SHARED);
    assert!(backups(&dir).is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_shared_profile_does_not_open_on_a_doubt() {
    let profile = profile("doute");
    let dir = &profile.0;
    // Une base plus récente que ce binaire.
    let newer = guard(dir, opening(true, Some(13), 9)).expect_err("refus");
    assert!(matches!(newer, Refusal::Newer { found: 13, schema: 12 }));
    assert!(newer.message().contains("v13"));
    assert!(
        backups(dir).is_empty() && read_marker(dir).is_none(),
        "rien n'a été écrit"
    );
    // Une sauvegarde impossible (`backups` est un fichier).
    std::fs::write(dir.join(BACKUP_FOLDER), "pas un dossier").expect("fichier");
    let failed = guard(dir, opening(true, Some(11), 9)).expect_err("refus");
    assert!(matches!(failed, Refusal::Failed(_)));
    assert!(failed.message().contains("Rien n'a été ouvert"));
    // Le même doute dans un profil à soi : un avis, et l'on continue.
    let lenient = Opening {
        strict: false,
        ..opening(false, Some(11), 9)
    };
    assert_eq!(guard(dir, lenient).expect("pas de refus"), None);
    assert!(copy(dir, Reason::FirstShared, 9).is_err());
}
