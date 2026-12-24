//! La PLACE de la vidéo dans l'arbre de GPUI : un élément transparent dont le cadre est lu à son
//! `prepaint` (bornes en repère fenêtre, défilement compris) pour y poser la couche native, rangée
//! SOUS la vue de GPUI. La page ne peint rien à cet endroit — sauf sous X11, où l'élément peint
//! lui-même l'image de mpv (`surface/linux_render.rs`).

use gpui::{Entity, IntoElement, Styled, canvas};

use super::player::Player;
use super::surface::{RectPt, VideoSurface};

#[derive(Default)]
pub struct SlotHandle {
    rect: Option<RectPt>,
    mounted: bool,
}

impl SlotHandle {
    /// La surface vient de naître : elle prend le cadre déjà connu, ou reste cachée.
    pub fn attach(&mut self, surface: &mut dyn VideoSurface) {
        match (self.mounted, self.rect) {
            (true, Some(rect)) => {
                surface.place(rect);
                surface.show();
            }
            _ => surface.hide(),
        }
    }

    pub fn detach(&mut self) {
        self.rect = None;
    }

    /// Nouveau cadre lu ; rend vrai s'il a changé (ou s'il revient après un démontage).
    pub fn moved(&mut self, rect: RectPt) -> bool {
        let changed = self.rect != Some(rect) || !self.mounted;
        self.rect = Some(rect);
        self.mounted = true;
        changed
    }

    pub fn unmounted(&mut self) {
        self.mounted = false;
    }
}

/// La place de la vidéo de ce lecteur : à poser là où l'image doit paraître (elle prend toute la
/// place que son parent lui donne). Sa couche suit ce cadre à chaque image dessinée.
pub fn video_slot(player: Entity<Player>) -> impl IntoElement {
    let painter = player.clone();
    canvas(
        move |bounds, window, cx| {
            // Un calque du système à cette place : jamais dans une vue rejouée ailleurs.
            window.never_carry();
            // Hors de tout rendu d'entité (phase `prepaint`) : le lecteur peut être tenu.
            player.update(cx, |player, _| player.place(bounds.into()));
            #[cfg(target_os = "linux")]
            follow_window(&player, cx);
        },
        // X11 : l'image de mpv peinte ICI, sous tout ce qui suit dans la scène (`linux_render.rs`).
        move |bounds, _, window, cx| {
            painter.update(cx, |player, cx| {
                if let Some(surface) = player.inner.surface.as_deref_mut() {
                    surface.paint(bounds, window, cx);
                }
            });
        },
    )
    .size_full()
}

/// Wayland : la fenêtre vient d'être redimensionnée — le nouveau cadre de la vidéo s'applique AVEC
/// l'image de la fenêtre (sous-surface synchrone le temps de ce dépôt) ; au tour suivant, cette
/// image partie, elle redevient libre (`surface/linux_wayland/place.rs`).
#[cfg(target_os = "linux")]
fn follow_window(player: &Entity<Player>, cx: &mut gpui::App) {
    let held = |player: &Player| player.inner.surface.as_deref().is_some_and(|s| s.frame_held());
    if !held(player.read(cx)) {
        return;
    }
    let player = player.downgrade();
    cx.spawn(async move |cx| {
        let _ = player.update(cx, |player, _| {
            if let Some(surface) = player.inner.surface.as_deref_mut() {
                surface.release_frame();
            }
        });
    })
    .detach();
}
