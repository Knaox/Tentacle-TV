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
//! `page::bleed()` est ce que son contenu doit laisser à gauche, et `width` reste la largeur utile.
use std::cell::Cell;

use gpui::{App, Bounds, Pixels, Window, point, px, size};

/// La colonne, ouverte et repliée, et sa marge tout autour (`--side`).
pub const COLUMN_WIDTH: f32 = 216.0;
pub const COLUMN_THIN: f32 = 64.0;
pub const COLUMN_INSET: f32 = 10.0;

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
    static SILENT: Cell<bool> = const { Cell::new(false) };
}

/// La page qui se dessine parle-t-elle pour l'app (son film, son nom, ce qu'elle garde) ? Non quand on
/// l'a quittée : elle se dessine encore, le temps de sa sortie (`theme::silent`).
pub fn speaks() -> bool {
    !SILENT.get()
}

pub(crate) fn in_silence<R>(run: impl FnOnce() -> R) -> R {
    let before = SILENT.replace(true);
    let result = run();
    SILENT.set(before);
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

/// Ma boîte passe SOUS la colonne (à dire dans le constructeur de la page ; oublié à la navigation).
pub fn claim_bleed(_: &mut App) {
    BLEEDS.set(true);
}

/// Ce que le CONTENU d'une page qui passe sous la colonne laisse à gauche ; 0 pour les autres.
pub fn bleed() -> Pixels {
    if BLEEDS.get() { place().left } else { px(0.0) }
}

/// La coquille : la page courante passe-t-elle sous la colonne ?
pub fn bleeds() -> bool {
    BLEEDS.get()
}

/// La coquille : une page va naître, elle redira ce qu'elle veut. Rend ce que voulait la précédente.
pub fn reset_bleed() -> bool {
    BLEEDS.replace(false)
}
