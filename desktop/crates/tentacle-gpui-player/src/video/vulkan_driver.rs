//! macOS : le pilote Vulkan est CELUI DU PAQUET, et lui seul.
//!
//! libplacebo passe par le chargeur Vulkan, qui cherche ses pilotes (manifestes ICD) dans le
//! paquet PUIS dans les dossiers du système : sur un Mac où Homebrew a `molten-vk`, il chargeait
//! les deux MoltenVK (`objc: Class MVKBlockObserver is implemented in both …`, relevé de `perf`
//! le 14/11) — et rien ne disait lequel servait. Un Mac sans Homebrew n'aurait pas eu le même
//! pilote que celui des essais. `VK_DRIVER_FILES` nomme le manifeste du paquet : le chargeur
//! n'en lit alors aucun autre.

use std::path::PathBuf;

/// Le manifeste que l'empaquetage pose (`packaging/macos/embed-dylibs.sh`).
fn bundled_manifest() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let manifest = exe.parent()?.join("../Resources/vulkan/icd.d/MoltenVK_icd.json");
    manifest.is_file().then_some(manifest)
}

/// À appeler au tout début du processus (avant tout autre fil). Sans paquet (binaire de
/// développement) ou si l'utilisateur a déjà nommé un pilote : rien.
pub fn pin_bundled() {
    if std::env::var_os("VK_DRIVER_FILES").is_some() || std::env::var_os("VK_ICD_FILENAMES").is_some() {
        return;
    }
    let Some(manifest) = bundled_manifest() else { return };
    // SAFETY : appelée par `app::run` avant la création de l'exécuteur et de la fenêtre —
    // aucun autre fil ne lit l'environnement à cet instant.
    unsafe {
        std::env::set_var("VK_DRIVER_FILES", &manifest);
        // L'ancien nom, pour un chargeur d'avant la 1.3.207.
        std::env::set_var("VK_ICD_FILENAMES", &manifest);
    }
}
