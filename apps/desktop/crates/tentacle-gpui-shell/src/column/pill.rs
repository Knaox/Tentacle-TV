//! LA PASTILLE de la ligne courante COULE d'une section à l'autre : son bord d'attaque part devant, l'autre suit, et
//! elle s'étire entre les deux. Elle est posée tout de suite sous la ligne choisie ; seule sa forme rattrape
//! (`motion::mover`), la colonne ne se redessine pas.
use std::cell::RefCell;

use gpui::{App, Bounds, IntoElement, Pixels, SharedString, Window, canvas, div, prelude::*, px};
use tentacle_gpui_kit::motion::mover::{self, Go, mover};
use tentacle_gpui_kit::motion::spring::{LEADS, TRAILS};
use tentacle_gpui_kit::theme;

use crate::nav_places;

/// Ce qu'il en est d'une ligne.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Lit {
    Off,
    /// Allumée sur place (un panneau du pied, ouvert).
    Still,
    /// La page courante : la pastille y coule.
    Flowing,
}

impl Lit {
    pub fn still(on: bool) -> Self {
        if on { Self::Still } else { Self::Off }
    }

    pub fn flowing(on: bool) -> Self {
        if on { Self::Flowing } else { Self::Off }
    }
}

thread_local! {
    /// La ligne qu'elle a quittée, et sa largeur.
    static LAST: RefCell<Option<(SharedString, Pixels)>> = const { RefCell::new(None) };
}

fn key() -> u64 {
    mover::key("column.pill")
}

/// La pastille, à poser dans une ligne `relative()`, sous son contenu.
pub(super) fn pill(row: SharedString) -> impl IntoElement {
    let watch = canvas(
        move |bounds, window, cx| flow(&row, bounds, window, cx),
        |_, _, _, _| {},
    );
    let fill = div()
        .absolute()
        .inset_0()
        .rounded(px(11.0))
        .bg(theme::nav_current())
        .child(watch.absolute().inset_0());
    mover(key(), fill)
}

fn flow(row: &SharedString, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
    let before = LAST.replace(Some((row.clone(), bounds.size.width)));
    let Some((left, width)) = before.filter(|(left, _)| left != row) else {
        return;
    };
    // Repliée ou dépliée entre-temps, la colonne n'a plus les mêmes lignes.
    let Some(from) = nav_places::of(&left).filter(|_| width == bounds.size.width) else {
        return;
    };
    let away = (from.top() - bounds.top()) / bounds.size.height;
    // Vers le bas, le bas mène ; vers le haut, le haut.
    let trailing = [away < 0.0, false, away > 0.0, false];
    let how = Go::with(LEADS).trailing(trailing, TRAILS);
    mover::restretch(key(), away, how, window, cx);
}
