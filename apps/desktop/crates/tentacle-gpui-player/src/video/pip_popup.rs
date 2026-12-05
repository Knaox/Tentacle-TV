//! Le POPUP du PiP ancré (Linux) : un `xdg_popup` de GPUI posé sur le coin haut-gauche de la
//! fenêtre de l'application, à sa taille, sans ajustement (il ne glisse ni ne rétrécit au bord de
//! l'écran) ni saisie exclusive — il ne prend ni le clavier ni les clics hors de sa carte. Une
//! surface FILLE de la fenêtre : le compositeur la déplace avec elle. Sa taille suit celle de la
//! fenêtre (`resize_popup`) ; s'il se ferme sans nous (le compositeur peut le congédier), la
//! lecture revient au lecteur plutôt que de rester une image sans commandes.

use std::cell::Cell;

use gpui::popup::{PopupAnchor, PopupConstraintAdjustment, PopupGravity, PopupOptions};
use gpui::{
    AnyWindowHandle, Bounds, Context, WindowBackgroundAppearance, WindowBounds, WindowHandle, WindowKind,
    WindowOptions, point, px, size,
};

use crate::pip::PipView;

use super::super::super::player::Player;
use super::super::screen;

thread_local! {
    /// La taille redemandée en dernier au popup (une fois par taille : jamais une boucle).
    static ASKED: Cell<(f64, f64)> = const { Cell::new((0.0, 0.0)) };
}

/// Le popup naît à la taille `whole`.
pub(super) fn asked(whole: (f64, f64)) {
    ASKED.with(|asked| asked.set(whole));
}

/// Les options de la fenêtre GPUI du popup, enfant de `parent`, à la taille `whole` (points).
pub(super) fn options(parent: AnyWindowHandle, whole: (f64, f64)) -> WindowOptions {
    let whole = size(px(whole.0 as f32), px(whole.1 as f32));
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::new(point(px(0.0), px(0.0)), whole))),
        titlebar: None,
        focus: false,
        kind: WindowKind::AnchoredPopup(PopupOptions {
            parent,
            anchor_rect: Bounds::new(point(px(0.0), px(0.0)), size(px(1.0), px(1.0))),
            anchor: PopupAnchor::TopLeft,
            gravity: PopupGravity::BottomRight,
            constraint_adjustment: PopupConstraintAdjustment::empty(),
            offset: point(px(0.0), px(0.0)),
            grab: false,
        }),
        // Jamais « active » (pas de clavier) : sans bridage, comme la fenêtre flottante.
        inactive_frame_interval: None,
        is_movable: false,
        is_resizable: false,
        is_minimizable: false,
        window_background: WindowBackgroundAppearance::Transparent,
        ..WindowOptions::default()
    }
}

impl Player {
    /// Le popup couvre la fenêtre de l'application : à la taille `whole` (une demande par taille).
    pub(super) fn resize_popup(&self, whole: (f64, f64), cx: &mut Context<Self>) {
        if ASKED.with(|asked| asked.replace(whole)) == whole {
            return;
        }
        if let Some(handle) = self.pip_window {
            let _ = handle.update(cx, |_, window, _| {
                window.resize(size(px(whole.0 as f32), px(whole.1 as f32)));
            });
        }
    }

    /// Ancrée : le popup dit sa taille. Né pendant que la fenêtre changeait (on réduit depuis le
    /// plein écran), il a pu garder l'ancienne (une demande d'avant sa première pose est perdue).
    pub(in crate::video) fn popup_configured(&mut self, width: f64, height: f64, cx: &mut Context<Self>) {
        let whole = screen::home().size;
        log::info!(
            "PiP ancré, popup posé à {width:.0}×{height:.0} (fenêtre {:.0}×{:.0})",
            whole.0,
            whole.1
        );
        if (whole.0 - width).abs() > 0.5 || (whole.1 - height).abs() > 0.5 {
            ASKED.with(|asked| asked.set((width, height)));
            self.resize_popup(whole, cx);
        }
    }

    /// Le popup est guetté : fermé sans nous, la lecture revient au lecteur.
    pub(super) fn watch_popup(&mut self, handle: WindowHandle<PipView>, cx: &mut Context<Self>) {
        if let Ok(view) = handle.entity(cx) {
            cx.observe_release(&view, move |player, _, cx| {
                // Fermé par nous, il n'est déjà plus la fenêtre PiP du lecteur.
                if player.pip_window == Some(handle) {
                    player.pip_window = None;
                    player.exit_pip(true, cx);
                }
            })
            .detach();
        }
    }
}
