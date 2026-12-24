//! La SESSION PLEIN ÉCRAN du lecteur — `player_fullscreen_enter` / `player_fullscreen_leave` de la
//! référence (`useMpvCommands.ts`, `useDesktopPlayerExit.ts`) : à son ouverture, le lecteur retient
//! si la fenêtre était DÉJÀ en plein écran ; quitté, il ne défait que le plein écran qu'il a pris
//! lui-même (bouton, F, double clic, F11 pendant la lecture) — celui que l'utilisateur avait posé
//! avant de lancer le titre reste le sien.
//!
//! - L'épisode enchaîné rouvre le lecteur SANS rouvrir la session : quitter après plusieurs épisodes
//!   rend encore l'état d'avant le premier.
//! - Réduite en incrustation, la session se ferme sans rien défaire : Linux et Windows ont déjà
//!   rendu le plein écran (`pip.rs`), macOS le GARDE pendant le PiP (L-1) ; le retour au lecteur
//!   en ouvre une autre, sur la fenêtre telle que l'utilisateur l'a laissée pendant le PiP.
//!
//! Linux SEULEMENT pour ce qui est RENDU (`GIVES_BACK`) : une fenêtre en plein écran n'y a plus de
//! barre de titre, et la page retrouvée n'offrait aucune sortie (retour de Damien, 03/12). macOS garde
//! son espace plein écran, comme la référence ; Windows reste tel quel tant qu'il n'a pas été éprouvé
//! sur une vraie machine (`packaging/A-TESTER-WINDOWS.md`).

use gpui::{AnyWindowHandle, Context, Window};
use tentacle_gpui_kit::route;

use super::PlayerStage;

/// Ce système rend-il, à la sortie du lecteur, le plein écran que le lecteur a pris ?
const GIVES_BACK: bool = cfg!(target_os = "linux");

/// Ce système GARDE-t-il le plein écran de la fenêtre en passant en PiP ?
///
/// macOS : oui (L-1, retour de Damien du 04/12 : « l'application ne reste pas en plein écran ») —
/// ancré, le PiP est une fenêtre FILLE de la fenêtre plein écran, dans son Space
/// (`FullScreenAuxiliary`, `pip/macos_window.rs`) ; détaché, il flotte au-dessus de ce Space
/// (`CanJoinAllSpaces`). Ce que l'utilisateur fait du plein écran pendant le PiP est à lui : le
/// retour au lecteur n'y touche pas.
///
/// Linux et Windows : la fenêtre quitte le plein écran le temps du PiP et le retrouve au retour,
/// comme avant — jamais éprouvés sur une vraie machine en gardant le plein écran (Linux : l'envol
/// de l'image et la superposition `layer-shell` détachée ; Windows : rien n'y a été essayé).
const KEEPS_FULLSCREEN: bool = cfg!(target_os = "macos");

/// La fenêtre quitte-t-elle le plein écran pour ouvrir le PiP ? Seulement si elle y est, et sur un
/// système qui ne le garde pas.
fn leaves_fullscreen(fullscreen: bool, keeps: bool) -> bool {
    fullscreen && !keeps
}

/// La fenêtre de ce système, en plein écran ou non, le quitte-t-elle pour ouvrir le PiP ?
pub(super) fn leaves_for_pip(fullscreen: bool) -> bool {
    leaves_fullscreen(fullscreen, KEEPS_FULLSCREEN)
}

/// La session ouverte : la fenêtre du lecteur, et si elle était en plein écran quand il l'a trouvée.
struct Found<W> {
    window: W,
    fullscreen: bool,
}

/// `W` : la fenêtre (les essais en posent une factice).
pub(super) struct FullscreenScope<W = AnyWindowHandle> {
    found: Option<Found<W>>,
}

impl<W> Default for FullscreenScope<W> {
    fn default() -> Self {
        Self { found: None }
    }
}

impl<W> FullscreenScope<W> {
    /// Le lecteur s'ouvre sur cette fenêtre. Une session déjà ouverte (épisode enchaîné, même titre
    /// rouvert) garde ce qu'elle a trouvé la PREMIÈRE fois.
    pub(super) fn enter(&mut self, window: W, fullscreen: bool) {
        if self.found.is_none() {
            self.found = Some(Found { window, fullscreen });
        }
    }

    /// La session se ferme sans rien défaire (la réduction en incrustation a rendu le plein écran).
    pub(super) fn forget(&mut self) {
        self.found = None;
    }

    /// Le lecteur est quitté : la session se ferme. Rend la fenêtre dont le plein écran, s'il y en a
    /// un, est celui du LECTEUR (il l'avait trouvée fenêtrée) ; `None` : rien à défaire.
    pub(super) fn leave(&mut self) -> Option<W> {
        let found = self.found.take()?;
        (!found.fullscreen).then_some(found.window)
    }
}

impl FullscreenScope {
    /// Ouvre la session sur la fenêtre du lecteur, dans l'état où elle est.
    pub(super) fn enter_in(&mut self, window: &Window) {
        self.enter(window.window_handle(), window.is_fullscreen());
    }
}

impl PlayerStage {
    /// La navigation a changé. Hors de la route du lecteur, la lecture se ferme (dernière position
    /// rapportée) et la fenêtre est rendue comme le lecteur l'a trouvée ; réduite en incrustation,
    /// elle survit à la navigation.
    pub(super) fn on_route(&mut self, cx: &mut Context<Self>) {
        let path = route::current(cx).path;
        super::lights::follow_route(&path);
        if path.starts_with("/watch/") {
            return;
        }
        if self.in_pip() {
            self.fullscreen_scope.forget();
            return;
        }
        if self.is_open() {
            // La page qui prend sa place n'est à l'écran que dans quelques images : la vidéo attend dessous.
            if let Some(playing) = &self.playing {
                playing.player.update(cx, |player, _| player.part_under_the_page());
            }
            self.close_because("route", cx);
        }
        let Some(window) = self.fullscreen_scope.leave().filter(|_| GIVES_BACK) else {
            return;
        };
        // DIFFÉRÉ : la navigation peut arriver pendant la mise à jour de cette fenêtre, qui ne se
        // prête pas une seconde fois. L'état se lit À CE MOMENT-LÀ : Échap ou F ont pu le rendre.
        cx.defer(move |cx| {
            let _ = window.update(cx, |_, window, _| {
                if window.is_fullscreen() {
                    window.toggle_fullscreen();
                }
            });
        });
    }
}

#[cfg(test)]
mod tests {
    use super::{FullscreenScope, leaves_fullscreen};

    /// Une session sur une fenêtre factice, trouvée dans cet état.
    fn opened(fullscreen: bool) -> FullscreenScope<&'static str> {
        let mut scope = FullscreenScope::default();
        scope.enter("main", fullscreen);
        scope
    }

    #[test]
    fn the_player_gives_back_the_fullscreen_it_took() {
        // Fenêtrée à l'ouverture : tout plein écran à la sortie est celui du lecteur.
        assert_eq!(opened(false).leave(), Some("main"));
    }

    #[test]
    fn the_fullscreen_of_the_user_stays() {
        // Plein écran AVANT de lancer le titre (F11 sur une page) : quitter le lecteur n'y touche pas.
        assert_eq!(opened(true).leave(), None);
    }

    #[test]
    fn a_chained_episode_keeps_what_the_first_one_found() {
        // Épisode 1 ouvert fenêtré, mis en plein écran ; l'épisode 2 rouvre le lecteur en plein écran.
        let mut scope = opened(false);
        scope.enter("main", true);
        assert_eq!(
            scope.leave(),
            Some("main"),
            "quitter après deux épisodes rend l'état d'avant le premier"
        );
        // L'inverse : plein écran de l'utilisateur, quitté puis repris pendant la série — il reste.
        let mut scope = opened(true);
        scope.enter("main", false);
        assert_eq!(scope.leave(), None);
    }

    #[test]
    fn leaving_closes_the_session() {
        let mut scope = opened(false);
        assert_eq!(scope.leave(), Some("main"));
        assert_eq!(scope.leave(), None, "une sortie sans session ne défait rien");
        // La lecture suivante ouvre une session NEUVE, sur l'état du moment.
        scope.enter("main", true);
        assert_eq!(scope.leave(), None);
    }

    #[test]
    fn reduced_to_pip_the_session_ends_without_undoing_anything() {
        let mut scope = opened(false);
        scope.forget();
        assert_eq!(scope.leave(), None, "le PiP a rendu (ou gardé, macOS) le plein écran");
        // Retour au lecteur : une session neuve. F11 pendant le PiP = le plein écran de l'utilisateur.
        scope.enter("main", true);
        assert_eq!(scope.leave(), None);
        // Retour au lecteur fenêtré, qui reprend SON plein écran d'avant le PiP : il le rendra.
        scope.enter("main", false);
        assert_eq!(scope.leave(), Some("main"));
    }

    #[test]
    fn a_system_that_keeps_fullscreen_never_leaves_it_for_the_pip() {
        // macOS (L-1) : en plein écran, la fenêtre y reste ; le retour au lecteur n'a rien à rendre.
        assert!(!leaves_fullscreen(true, true));
        assert!(!leaves_fullscreen(false, true));
    }

    #[test]
    fn elsewhere_the_window_leaves_fullscreen_only_if_it_is_in_it() {
        assert!(
            leaves_fullscreen(true, false),
            "Linux, Windows : quitté le temps du PiP"
        );
        assert!(
            !leaves_fullscreen(false, false),
            "fenêtrée : rien à quitter ni à rendre"
        );
    }
}
