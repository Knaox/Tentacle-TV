//! La FEUILLE LATÉRALE de l'administration : celle du KIT (`modal::open_side`, `Sheet.tsx`
//! `side="right"`, `.lg-sheet`) — le voile de la référence (noir à 0,55, sans flou : le flou est
//! sur la feuille), le glissement depuis la droite, Échap et le voile qui la referment, le focus
//! rendu à la fermeture. Les appelants gardent `open`, `open_sized`, `close`.
use gpui::{AnyView, App};
use tentacle_gpui_kit::components::modal;

/// `size` par défaut de la référence (« Nouveau ticket », la fiche d'un ticket).
const WIDTH: f32 = 520.0;

pub fn open(view: AnyView, cx: &mut App) {
    open_sized(view, WIDTH, cx);
}

/// Une feuille d'une autre largeur (la fiche d'un compte : 500, `DESKTOP_WIDTH_RIGHTS`).
pub fn open_sized(view: AnyView, width: f32, cx: &mut App) {
    modal::open_side(cx, width, move |_, _| view);
}

/// Ferme la feuille (la modale du dessus de la pile du kit).
pub fn close(cx: &mut App) {
    modal::close(cx);
}
