//! Le SYSTÈME D'ANIMATION commun (session `accueil` ; les autres zones y DEMANDENT ce qui leur
//! manque, `besoins/accueil.md`) : durées et courbes des jetons (`theme::DURATION_*`,
//! `theme::ease_*`), jamais un chiffre à la main. N'animer que l'opacité et la place ; rien ne
//! tourne hors écran ni au repos (une image n'est redemandée que pendant un mouvement).
//!
//! - `fade_in`, `rise_in` : l'entrée d'un bloc (une fois, à son identifiant) ;
//! - `Tween` : une transition interruptible (le `transition:` du CSS), lue au rendu ;
//! - `entrance` : l'entrée des rangées (`rowEntrance.ts`) — titre, cartes en cascade, lots ;
//! - `transition` : la transition d'un ÉTAT tenue par élément (survol, appui), interruptible ;
//! - `smooth_scroll` : le défilement doux de Chromium (flèches d'une rangée, carrousels) ;
//! - `billboard` : le décor d'une bannière (accueil, « Pour vous », accueil hors ligne) ;
//! - `spring` : les ressorts, en jetons nommés — tout ce que la main touche ;
//! - `homecoming` : le portrait d'un profil se range en avatar, l'app monte autour ;
//! - `stack` : des calques qui se voient dans un ordre et se cliquent dans un autre ;
//! - `aside` : la page glisse quand la colonne s'ouvre ou se replie ;
//! - `depth` : au défilement, l'image d'une scène traîne derrière sa page ;
//! - `flow` : les blocs d'une page glissent quand ce qui les précède change de hauteur ;
//! - `swap` : à la même place, un titre en chasse un autre ;
//! - `gesture` : le cœur éclate, le signet tombe, la coche se trace ; `seen` : ce qui se joue quand on le voit ;
//! - `grow` : une barre pousse ;
//! - `lean` : une carte se penche vers le pointeur ;
//! - `setting` : le réglage « Animations », et l'accord de GPUI avec `device::reduced_motion` ;
//! - `mover` : tout ce qui bouge DANS une page (une affiche qui vole, une feuille qui sort de son bouton) ;
//! - `plane` : une page entière montrée à une autre échelle, à une autre place, fondue, sans être redessinée.
//!
//! GPUI n'a pas de `transform` d'élément, mais notre copie (`vendor/gpui-pre`) multiplie les PRIMITIVES d'un sous-arbre :
//! une vraie échelle, une vraie translation, une vraie opacité, textures nettes, vues en cache rejouées telles quelles.
//! `plane` le fait d'une page entière ; `mover`, de n'importe quel élément, sans que sa page se redessine. Préfère-les
//! à toute taille, marge ou opacité animée : elles refont une mise en page, ou une vue, à chaque image.
pub mod aside;
pub mod billboard;
pub mod depth;
pub mod entrance;
pub mod flow;
pub mod gesture;
pub mod grow;
pub mod homecoming;
pub mod lean;
pub mod mover;
pub mod plane;
pub mod seen;
pub mod setting;
pub mod smooth_scroll;
pub mod spring;
pub mod stack;
pub mod swap;
pub mod timed;
pub mod transition;

use std::time::Duration;

use gpui::{Animation, AnimationElement, AnimationExt, ElementId, IntoElement, Styled, px};

pub use crate::cards::Tween;
use crate::theme;
pub use smooth_scroll::{SMOOTH_SCROLL, smooth_scroll, smooth_scroll_at};
pub use transition::{
    HoverTrack, PressTrack, hover, hover_held, mix, mix_rgba, press, press_round, transition, transition_in_out,
};

/// Fondu d'apparition (`opacity 0 → 1`), à la courbe `ease-out` du CSS.
pub fn fade_in<E: IntoElement + Styled + 'static>(
    id: impl Into<ElementId>,
    element: E,
    duration: Duration,
) -> AnimationElement<E> {
    element.with_animation(
        id,
        Animation::new(duration).with_easing(theme::ease_out_css()),
        |element, t| element.opacity(t),
    )
}

/// Entrée d'un bloc : il monte de `rise` points en apparaissant (`--ease-out` des jetons).
pub fn rise_in<E: IntoElement + Styled + 'static>(
    id: impl Into<ElementId>,
    element: E,
    duration: Duration,
    rise: f32,
) -> AnimationElement<E> {
    element.with_animation(
        id,
        Animation::new(duration).with_easing(theme::ease_out()),
        move |element, t| element.opacity(t).mt(px(rise * (1.0 - t))),
    )
}
