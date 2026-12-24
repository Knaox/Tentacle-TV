//! LA PLACE DE LA PAGE dans la fenêtre — la SEULE porte : la colonne, la gouttière de défilement et
//! (hors de la colonne, sur macOS) le bandeau des feux en sont retranchés. Aucune page ne se cale sur
//! `window.viewport_size().width`.
//!
//! ```ignore
//! let width = page::width(window);          // la largeur à remplir, colonne retranchée
//! let height = page::height(window);
//! page::claim_bleed(cx);                    // au constructeur : mon image passe SOUS la colonne
//! div().pl(page::bleed())                   // … et mon contenu commence après elle
//! ```
//! D'office la page est posée à droite de la colonne et n'en sait rien. Une page à grande image (la
//! scène de l'accueil, une fiche) DEMANDE à passer dessous : sa boîte fait alors toute la fenêtre,
//! `page::bleed()` est ce que son contenu doit laisser à gauche, `page::bleed_right()` à droite (la barre
//! de défilement se pose sur l'image), et `width` reste la largeur utile. Une page SANS colonne (« Qui
//! regarde ? ») qui le demande va, elle aussi, bord à bord : sous les feux, sans bandeau (`page::lights`).
use std::cell::Cell;

use gpui::{App, Bounds, Pixels, Size, Window, point, px, size};

/// La colonne, ouverte et repliée, et sa marge tout autour (`--side`).
pub const COLUMN_WIDTH: f32 = 216.0;
pub const COLUMN_THIN: f32 = 64.0;
pub const COLUMN_INSET: f32 = 10.0;

/// Où commence le contenu d'une page à colonne (`.top`) : sous le bouton de retour, qui finit à 56.
pub const TOP: Pixels = px(70.0);
/// Les marges d'une page (`.page`) : à gauche, après la colonne ; à droite.
pub const PAD_LEFT: Pixels = px(34.0);
pub const PAD_RIGHT: Pixels = px(40.0);
/// Les feux de macOS sans colonne : ce qu'ils prennent du coin haut gauche.
const LIGHTS: (f32, f32) = (78.0, 38.0);

/// Ce qui entoure la page : posé par la coquille avant de la construire et à chaque rendu.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Place {
    /// La colonne et sa marge ; 0 sans colonne.
    pub left: Pixels,
    /// Le bandeau des feux, pour une page sans colonne.
    pub top: Pixels,
    /// La gouttière de la barre de défilement.
    pub right: Pixels,
}

thread_local! {
    static PLACE: Cell<Place> = const { Cell::new(Place { left: px(0.0), top: px(0.0), right: px(8.0) }) };
    static BLEEDS: Cell<bool> = const { Cell::new(false) };
    static DARK: Cell<bool> = const { Cell::new(false) };
    static SCENE: Cell<Pixels> = const { Cell::new(px(0.0)) };
    /// Le passage de ma scène à la page claire (`paint::shore`).
    static SHORE: Cell<Pixels> = const { Cell::new(px(0.0)) };
    static FLAT: Cell<bool> = const { Cell::new(false) };
    static SILENT: Cell<bool> = const { Cell::new(false) };
}

/// La page qui se dessine parle-t-elle pour l'app (son film, son nom, ce qu'elle garde) ? Non quand on
/// l'a quittée : elle se dessine encore, le temps de sa sortie (`theme::silent`).
pub fn speaks() -> bool {
    !SILENT.get()
}

/// Dessine une page quittée : muette, et à SA place.
pub(crate) fn in_silence<R>(place: Place, bleeds: bool, run: impl FnOnce() -> R) -> R {
    let before = (SILENT.replace(true), PLACE.replace(place), BLEEDS.replace(bleeds));
    let result = run();
    SILENT.set(before.0);
    PLACE.set(before.1);
    BLEEDS.set(before.2);
    result
}

/// La coquille seule l'appelle. Rend vrai si la place a changé.
pub fn set_place(place: Place) -> bool {
    PLACE.replace(place) != place
}

pub fn place() -> Place {
    PLACE.get()
}

/// La largeur que la page doit remplir : colonne et gouttière retranchées.
pub fn width(window: &Window) -> Pixels {
    let place = place();
    (window.viewport_size().width - place.left - place.right).max(px(0.0))
}

/// La hauteur visible de la page.
pub fn height(window: &Window) -> Pixels {
    (window.viewport_size().height - place().top).max(px(0.0))
}

/// La place de la page en coordonnées de la fenêtre.
pub fn bounds(window: &Window) -> Bounds<Pixels> {
    let place = place();
    Bounds::new(point(place.left, place.top), size(width(window), height(window)))
}

/// Ma boîte passe SOUS la colonne, et va jusqu'au bord droit ; sans colonne, jusqu'en haut aussi. À dire
/// dans le constructeur de la page ; oublié à la navigation.
pub fn claim_bleed(_: &mut App) {
    BLEEDS.set(true);
    PLACE.set(Place {
        top: px(0.0),
        ..place()
    });
}

/// De même, et ma scène reste SOMBRE en clair (`theme::Scope::Dark`) : la colonne et le retour, qui
/// calculent ce qui est derrière eux, le savent alors. Dit `claim_bleed`.
pub fn claim_dark_scene(cx: &mut App) {
    claim_bleed(cx);
    DARK.set(true);
}

pub(crate) fn dark_scene() -> bool {
    DARK.get()
}

/// Ma boîte passe sous la colonne SANS image dessous : ma scène est un aplat sombre même en clair (Octave), haute
/// de ce que `scene_height` en dit — un point, s'il n'y en a pas : la page est alors toute la page. Dit
/// `claim_dark_scene`.
pub fn claim_dark_band(cx: &mut App) {
    claim_dark_scene(cx);
    FLAT.set(true);
    SCENE.set(px(1.0));
}

pub(crate) fn flat_scene() -> bool {
    FLAT.get()
}

/// La hauteur de MA scène, quand elle n'est pas celle de la fenêtre (une fiche : neuf dixièmes) : ce qui se
/// calcule sous la colonne et le retour s'arrête alors à son pied. À dire à chaque rendu (elle suit la fenêtre) ;
/// 0 : la fenêtre. Oubliée à la navigation.
pub fn scene_height(height: Pixels, cx: &mut App) {
    if speaks() && SCENE.replace(height) != height {
        cx.refresh_windows();
    }
}

/// La hauteur du passage sous ma scène, en clair (`paint::shore` la dit) : la colonne le voit aussi.
pub(crate) fn shore_height(height: Pixels, cx: &mut App) {
    if speaks() && SHORE.replace(height) != height {
        cx.refresh_windows();
    }
}

/// Ce passage, en parts de la scène, dans une fenêtre haute de `window`.
pub(crate) fn shore_in(window: f32) -> f32 {
    f32::from(SHORE.get()) * scenes_in(window) / window
}

/// Combien de scènes tiennent dans une fenêtre haute de `window` : 1 d'office.
pub(crate) fn scenes_in(window: f32) -> f32 {
    let height = f32::from(SCENE.get());
    if height > 0.0 { window / height } else { 1.0 }
}

/// Ce que le CONTENU d'une page qui passe sous la colonne laisse à gauche ; 0 pour les autres.
pub fn bleed() -> Pixels {
    if BLEEDS.get() { place().left } else { px(0.0) }
}

/// De même à droite : la barre de défilement, qui se pose alors sur l'image.
pub fn bleed_right() -> Pixels {
    if BLEEDS.get() { place().right } else { px(0.0) }
}

/// Les feux de macOS, dans le coin haut gauche d'une page sans colonne ou du lecteur : la place à leur
/// laisser. Zéro sous Windows, sous Linux et en plein écran.
pub fn lights(window: &Window) -> Size<Pixels> {
    if cfg!(target_os = "macos") && !window.is_fullscreen() {
        size(px(LIGHTS.0), px(LIGHTS.1))
    } else {
        Size::default()
    }
}

/// La coquille : la page courante passe-t-elle sous la colonne ?
pub fn bleeds() -> bool {
    BLEEDS.get()
}

/// La coquille : une page va naître, elle redira ce qu'elle veut. Rend ce que voulait la précédente.
pub fn reset_bleed() -> bool {
    DARK.set(false);
    SCENE.set(px(0.0));
    SHORE.set(px(0.0));
    FLAT.set(false);
    crate::paint::frost::crown::release();
    BLEEDS.replace(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gpui::test]
    fn a_scene_says_its_height_until_the_next_page(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            reset_bleed();
            assert_eq!(scenes_in(900.0), 1.0);
            scene_height(px(810.0), cx);
            assert!((scenes_in(900.0) - 900.0 / 810.0).abs() < 1e-6);
            // Une page quittée se dessine encore : elle ne parle plus pour la colonne.
            in_silence(place(), true, || scene_height(px(500.0), cx));
            assert!((scenes_in(900.0) - 900.0 / 810.0).abs() < 1e-6);
            reset_bleed();
            assert_eq!(scenes_in(900.0), 1.0);
        });
    }

    #[test]
    fn a_page_that_leaves_keeps_its_own_place() {
        let column = Place {
            left: px(226.0),
            top: px(0.0),
            right: px(8.0),
        };
        // Une fiche passait sous la colonne ; la bibliothèque qui arrive n'y passe pas.
        set_place(column);
        BLEEDS.set(false);
        in_silence(column, true, || {
            assert!(!speaks());
            assert_eq!((bleed(), bleed_right()), (px(226.0), px(8.0)));
        });
        assert!(speaks());
        assert_eq!(bleed(), px(0.0));
    }
}
