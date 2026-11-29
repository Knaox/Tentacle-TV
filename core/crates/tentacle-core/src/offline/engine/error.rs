//! Ce qui peut faire échouer un geste du moteur — une liste FERMÉE, sans
//! détail : un message de SQLite ou du système de fichiers peut porter un
//! chemin, il ne traverse jamais la porte.

use super::files::FsError;
use super::paths::InvalidPath;

#[derive(Debug)]
pub enum EngineError {
    /// La base locale a refusé (ou une valeur ne tient pas dans son schéma).
    Db(rusqlite::Error),
    /// Le système de fichiers a refusé.
    Fs(FsError),
    /// Un chemin relatif sort de la racine.
    InvalidPath,
}

pub type EngineResult<T> = Result<T, EngineError>;

impl EngineError {
    /// Le code qui traverse la porte.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Db(_) => "offline_storage",
            Self::Fs(FsError::DiskFull) => "disk-full",
            Self::Fs(_) => "offline_files",
            Self::InvalidPath => "invalid-path",
        }
    }
}

/// Un geste du moteur écrit `engine.pause(…)?` dans un traitement de la porte.
impl From<EngineError> for crate::door::Refusal {
    fn from(error: EngineError) -> Self {
        Self(error.code())
    }
}

impl From<rusqlite::Error> for EngineError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Db(error)
    }
}

impl From<FsError> for EngineError {
    fn from(error: FsError) -> Self {
        Self::Fs(error)
    }
}

impl From<InvalidPath> for EngineError {
    fn from(_: InvalidPath) -> Self {
        Self::InvalidPath
    }
}
