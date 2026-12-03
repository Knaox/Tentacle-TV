//! La SORTIE de l'app — une seule porte : « Quitter », la fenêtre fermée (bouton du compositeur,
//! Alt+F4), le canal de banc.
//!
//! Linux : GPUI ne démonte JAMAIS l'app. `cx.quit()` détruit tout DANS `Application::run` — les
//! fenêtres d'abord (leur rendu Vulkan, leurs objets Wayland), puis l'application elle-même, la
//! plateforme (la connexion Wayland) AVANT les entités. Or la scène du lecteur est un global : mpv
//! vit jusqu'au bout, son fil vidéo présente dans une fenêtre déjà détruite, et le lecteur rend sa
//! sous-surface à un affichage déjà fermé — SIGSEGV à chaque sortie pendant une lecture (un fil du
//! pilote NVIDIA, ou `wl_proxy_destroy` sur le fil principal ; relevé du 03/12/2026). Le `_exit(0)`
//! de `main.rs` vient APRÈS `run()` : trop tard. La sortie fait donc ici ce qu'elle DOIT encore
//! faire, puis le processus s'en va sans rien détruire :
//! 1. la lecture se ferme comme on quitte le lecteur (`playback::close_for_exit` → la scène du
//!    lecteur : la dernière position puis l'arrêt partent au moteur — la position de reprise ; un
//!    titre lu sur le disque écrit la sienne) ;
//! 2. ces remises sont ATTENDUES, bornées (`LAST_WORDS`) : serveur muet, on sort quand même ;
//! 3. une mise à jour prête est posée (`update::on_quit` — `_exit` ne joue pas les `atexit`) ;
//! 4. `_exit(0)`. Les réglages de l'appareil sont écrits à chaque geste : rien à vider.
//!
//! macOS et Windows : `cx.quit()`, inchangé (leur sortie n'a pas ce défaut).

use gpui::{App, Window};

/// Quitter l'app.
pub(crate) fn request(cx: &mut App) {
    #[cfg(target_os = "linux")]
    linux::leave(cx);
    #[cfg(not(target_os = "linux"))]
    cx.quit();
}

/// La fenêtre principale : sa fermeture par le système EST la sortie de l'app. Linux : GPUI ne la
/// détruit pas (son rendu partirait sous une lecture en cours) — une fenêtre PiP ouverte part
/// avec l'app, comme la lecture.
pub(crate) fn guard_main_window(window: &mut Window, cx: &mut App) {
    if cfg!(target_os = "linux") {
        window.on_window_should_close(cx, |_, cx| {
            request(cx);
            false
        });
    }
}

#[cfg(target_os = "linux")]
mod linux {
    use std::io::Write as _;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::{Duration, Instant};

    use gpui::App;
    use tentacle_gpui_kit::playback;

    /// Le plus long que la sortie attend les derniers rapports de la lecture.
    const LAST_WORDS: Duration = Duration::from_millis(2500);
    const POLL: Duration = Duration::from_millis(15);
    /// La sortie est en cours (un second « Quitter » ne la rejoue pas).
    static LEAVING: AtomicBool = AtomicBool::new(false);

    pub(super) fn leave(cx: &mut App) {
        if LEAVING.swap(true, Ordering::SeqCst) {
            return;
        }
        playback::close_for_exit(cx);
        cx.spawn(async move |cx| {
            let asked = Instant::now();
            while playback::has_last_words() && asked.elapsed() < LAST_WORDS {
                cx.background_executor().timer(POLL).await;
            }
            exit_now();
        })
        .detach();
    }

    fn exit_now() -> ! {
        crate::update::on_quit();
        let _ = std::io::stdout().flush();
        let _ = std::io::stderr().flush();
        // SAFETY : `_exit` termine le processus sur-le-champ, sans destructeur ni `atexit`.
        unsafe { libc::_exit(0) }
    }
}
