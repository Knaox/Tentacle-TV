//! L'icône de la marque dans l'exécutable WINDOWS (F-10) : GPUI la charge (ressource n° 1) pour la
//! fenêtre, son bouton de la barre des tâches et Alt+Tab. C'est l'`icon.ico` que `brand/generate-icons.py` écrit pour le
//! bureau (`apps/desktop/packaging/icons/`, la mascotte à chapeau sur transparent : `brand/windows.py` › `ICOS`),
//! jamais redessinée. Ailleurs, rien (macOS : le paquet et `platform::set_app_icon`).
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let icon = manifest.join("../../packaging/icons/icon.ico");
    println!("cargo:rerun-if-changed={}", icon.display());
    let out = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR"));
    let script = out.join("tentacle-icon.rc");
    // Des barres obliques : `rc.exe` et `llvm-rc` les lisent toutes deux, sans échappement.
    let path = icon.display().to_string().replace('\\', "/");
    std::fs::write(&script, format!("1 ICON \"{path}\"\n")).expect("écriture du script de ressources");
    // Sans compilateur de ressources (construction croisée), l'exécutable part sans icône : un avis.
    if let Err(why) = embed_resource::compile(&script, embed_resource::NONE).manifest_optional() {
        println!("cargo:warning=icône Windows non embarquée : {why}");
    }
}
