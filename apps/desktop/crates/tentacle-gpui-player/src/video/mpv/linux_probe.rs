//! Linux : la libmpv chargée connaît-elle le contexte `wlhostvk` (correctif
//! `packaging/deps/mpv-patches-linux/0004` : mpv dessine dans NOTRE sous-surface Wayland) ? La libmpv
//! d'une distribution ne le connaît pas : le poser quand même ferait échouer la sortie vidéo.
//!
//! La sonde : un cœur NON initialisé à qui l'on pose `gpu-context=wlhostvk` — mpv valide le nom dès
//! la pose (liste des contextes compilés), sans rien ouvrir ; puis il est détruit. Une fois par
//! processus. Reprise du bureau Rust d'avant (`Tentacle-Coeur`, `mpv/linux_probe.rs`).

use std::sync::OnceLock;

pub fn knows_wlhostvk() -> bool {
    static KNOWN: OnceLock<bool> = OnceLock::new();
    *KNOWN.get_or_init(|| {
        let Ok(api) = super::ffi::api() else { return false };
        // SAFETY : API 2.x de `client.h` ; le cœur n'est jamais initialisé, détruit aussitôt.
        let known = unsafe {
            let handle = (api.create)();
            if handle.is_null() {
                return false;
            }
            let r = (api.set_option_string)(handle, c"gpu-context".as_ptr(), c"wlhostvk".as_ptr());
            (api.terminate_destroy)(handle);
            r >= 0
        };
        if !known {
            eprintln!(
                "[lecteur] libmpv sans le contexte wlhostvk (celle de la distribution ?) : pas de vidéo — \
                 la chaîne du fork se construit par apps/desktop/packaging/linux/deps.sh"
            );
        }
        known
    })
}
