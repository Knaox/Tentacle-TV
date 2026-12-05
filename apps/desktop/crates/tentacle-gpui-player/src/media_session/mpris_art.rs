//! La pochette pour MPRIS : un FICHIER (`mpris:artUrl` en `file://`), jamais l'adresse d'origine
//! (elle peut porter le jeton du compte, et tout processus du bus la lirait). Un seul fichier à la
//! fois, dans le dossier d'exécution de l'utilisateur (`$XDG_RUNTIME_DIR`, un tmpfs à lui seul), au
//! nom neuf à chaque pochette (Plasma garde une image par adresse) ; l'ancien est effacé.

use std::path::PathBuf;

#[derive(Default)]
pub(super) struct ArtFile {
    current: Option<PathBuf>,
    count: u64,
}

impl ArtFile {
    /// Écrit la pochette ; rend son adresse `file://`, ou rien si l'écriture échoue.
    pub(super) fn write(&mut self, bytes: &[u8]) -> Option<String> {
        let dir = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from)?;
        self.clear();
        self.count += 1;
        let path = dir.join(format!("tentacle-mpris-{}-{}.img", std::process::id(), self.count));
        std::fs::write(&path, bytes).ok()?;
        let url = format!("file://{}", path.display());
        self.current = Some(path);
        Some(url)
    }

    pub(super) fn clear(&mut self) {
        if let Some(path) = self.current.take() {
            let _ = std::fs::remove_file(path);
        }
    }
}

impl Drop for ArtFile {
    fn drop(&mut self) {
        self.clear();
    }
}
