//! Le banc d'essai du moteur : un disque en mémoire (avec ses pannes à la
//! demande), une base en mémoire, des fichiers en file — le pendant de
//! `core/testkit.ts` (offline-core).

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use rusqlite::Connection;

use super::db::open_in_memory;
use super::files::{FileStore, FsError, FsResult, Volume, slash_dirname, slash_join};
use super::rows::OfflineVariant;
use super::store::{ClaimSpec, FileIdentity, claim_or_create_file};
use super::transfer::{StopTranscode, TransferJob};

pub const ROOT: &str = "/racine";

/// Une réponse enregistrée sur un vrai Jellyfin (`core/contract/jellyfin/offline/`).
pub fn recorded(name: &str) -> Vec<u8> {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../contract/jellyfin/offline")
        .join(name);
    std::fs::read(&path).unwrap_or_else(|error| panic!("pièce enregistrée illisible ({}) : {error}", path.display()))
}

#[derive(Default)]
pub struct MemoryFiles {
    files: RefCell<BTreeMap<String, Vec<u8>>>,
    dirs: RefCell<BTreeSet<String>>,
    pub fail_rename: Cell<bool>,
    pub fail_mkdirp: Cell<bool>,
    pub fail_remove: Cell<bool>,
}

impl MemoryFiles {
    pub fn has_dir(&self, dir: &str) -> bool {
        self.dirs.borrow().contains(dir)
    }

    pub fn text(&self, target: &str) -> Option<String> {
        self.files
            .borrow()
            .get(target)
            .map(|bytes| String::from_utf8_lossy(bytes).into_owned())
    }
}

impl FileStore for MemoryFiles {
    fn sep(&self) -> &str {
        "/"
    }

    fn join(&self, parts: &[&str]) -> String {
        slash_join(parts)
    }

    fn dirname(&self, target: &str) -> String {
        slash_dirname(target)
    }

    fn exists(&self, target: &str) -> bool {
        self.files.borrow().contains_key(target) || self.dirs.borrow().contains(target)
    }

    fn size(&self, target: &str) -> Option<i64> {
        self.files
            .borrow()
            .get(target)
            .map(|bytes| i64::try_from(bytes.len()).unwrap_or(i64::MAX))
    }

    fn mkdirp(&self, dir: &str) -> FsResult<()> {
        if self.fail_mkdirp.get() {
            return Err(FsError::Other);
        }
        self.dirs.borrow_mut().insert(dir.to_owned());
        Ok(())
    }

    fn write_bytes(&self, target: &str, bytes: &[u8]) -> FsResult<()> {
        self.files.borrow_mut().insert(target.to_owned(), bytes.to_vec());
        Ok(())
    }

    fn append_bytes(&self, target: &str, bytes: &[u8]) -> FsResult<()> {
        self.files
            .borrow_mut()
            .entry(target.to_owned())
            .or_default()
            .extend_from_slice(bytes);
        Ok(())
    }

    fn read_bytes(&self, target: &str) -> FsResult<Vec<u8>> {
        self.files.borrow().get(target).cloned().ok_or(FsError::NotFound)
    }

    fn read_at(&self, target: &str, offset: u64, length: usize) -> FsResult<Vec<u8>> {
        let bytes = self.read_bytes(target)?;
        let from = usize::try_from(offset).unwrap_or(usize::MAX).min(bytes.len());
        Ok(bytes[from..from.saturating_add(length).min(bytes.len())].to_vec())
    }

    fn write_at(&self, target: &str, offset: u64, bytes: &[u8]) -> FsResult<()> {
        let mut files = self.files.borrow_mut();
        let file = files.get_mut(target).ok_or(FsError::NotFound)?;
        let from = usize::try_from(offset).map_err(|_| FsError::Other)?;
        let place = file.get_mut(from..from + bytes.len()).ok_or(FsError::Other)?;
        place.copy_from_slice(bytes);
        Ok(())
    }

    fn remove(&self, target: &str) -> FsResult<()> {
        if self.fail_remove.get() {
            return Err(FsError::Other);
        }
        self.files.borrow_mut().remove(target);
        Ok(())
    }

    fn remove_tree(&self, dir: &str) -> FsResult<()> {
        let prefix = format!("{dir}/");
        self.files.borrow_mut().retain(|path, _| !path.starts_with(&prefix));
        self.dirs
            .borrow_mut()
            .retain(|path| path != dir && !path.starts_with(&prefix));
        Ok(())
    }

    fn rename(&self, from: &str, to: &str) -> FsResult<()> {
        if self.fail_rename.get() {
            return Err(FsError::Other);
        }
        let bytes = self.files.borrow_mut().remove(from).ok_or(FsError::NotFound)?;
        self.files.borrow_mut().insert(to.to_owned(), bytes);
        Ok(())
    }

    fn list_files(&self, dir: &str) -> Vec<String> {
        let prefix = format!("{dir}/");
        self.files
            .borrow()
            .keys()
            .filter_map(|path| path.strip_prefix(&prefix))
            .filter(|name| !name.contains('/'))
            .map(str::to_owned)
            .collect()
    }
}

/// Un disque en mémoire et son volume, à la racine `ROOT`.
pub fn memory_volume() -> (Rc<MemoryFiles>, Volume) {
    let files = Rc::new(MemoryFiles::default());
    let volume = Volume {
        files: files.clone(),
        root: ROOT.to_owned(),
    };
    (files, volume)
}

pub fn database() -> Connection {
    open_in_memory().expect("la base en mémoire s'ouvre")
}

pub fn identity(item_id: &str, variant: OfflineVariant, preset: Option<&str>) -> FileIdentity {
    FileIdentity {
        item_id: item_id.to_owned(),
        media_source_id: format!("{item_id}-src"),
        variant,
        preset: preset.map(str::to_owned),
    }
}

/// Met un fichier en file pour `user`, à l'heure `now_ms` ; rend son identifiant.
pub fn enqueue(db: &Connection, item_id: &str, variant: OfflineVariant, user: &str, now_ms: i64) -> i64 {
    let preset = (variant == OfflineVariant::Light).then_some("p720");
    let extension = if variant == OfflineVariant::Original {
        "mkv"
    } else {
        "mp4"
    };
    let spec = ClaimSpec {
        identity: identity(item_id, variant, preset),
        user_id: user.to_owned(),
        rel_path: format!("media/{item_id}/{}.{extension}", variant.as_str()),
        expected_size: None,
        auto_delete_after_watch: false,
        now_ms,
    };
    claim_or_create_file(db, &spec).expect("la mise en file passe").file_id
}

pub const FINAL: &str = "/racine/media/film/original.mkv";
pub const PART: &str = "/racine/media/film/original.mkv.part";

/// Le travail d'un transfert vers le serveur Tentacle, tel que le moteur le pose.
pub fn job(variant: OfflineVariant, expected_size: Option<i64>) -> TransferJob {
    TransferJob {
        url: "https://tentacle.test/api/downloads/original/film?mediaSourceId=film-src".to_owned(),
        headers: vec![("Authorization".to_owned(), "Bearer jeton".to_owned())],
        final_path: FINAL.to_owned(),
        variant,
        expected_size,
        transcode_session: None,
        stop: StopTranscode {
            base_url: "https://tentacle.test/api/jellyfin/Videos/ActiveEncodings".to_owned(),
            headers: vec![("X-Emby-Token".to_owned(), "jeton".to_owned())],
        },
        resumable: None,
        release: None,
        forbidden_is_unavailable: false,
    }
}
