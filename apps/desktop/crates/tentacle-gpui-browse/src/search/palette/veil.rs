//! LA PAGE DERRIÈRE LA PALETTE s'efface dans ses propres couleurs. La maquette la floute ; GPUI ne sait pas
//! flouter ce qui est derrière un élément, et le flou du système (verre allumé seulement) noyait la page
//! dans un gris. On peint donc ce qu'un grand flou en laisserait : les couleurs du film et de ses lumières
//! (`paint::frost`, une vingtaine de points calculés), presque opaques, puis un peu de nuit. Le même rendu
//! partout, avec et sans verre, sans texture ni image de plus.
use gpui::{Div, div, prelude::*, px};
use tentacle_gpui_kit::paint::frost::{self, Grade};
use tentacle_gpui_kit::theme::{self, ThemeMode};

/// Ce que la page garde de net à travers le voile : une forme, plus un texte.
const GHOST: f32 = 0.09;

/// `(la nuit par-dessus, à gauche comme à droite)`.
fn night() -> gpui::Rgba {
    match theme::mode() {
        ThemeMode::Dark => theme::hex_alpha(0x000000, 0.52),
        ThemeMode::Light => theme::hex_alpha(0x000000, 0.16),
    }
}

pub(super) fn veil() -> Div {
    div()
        .absolute()
        .inset_0()
        .child(
            div()
                .absolute()
                .inset_0()
                .opacity(1.0 - GHOST)
                .child(frost::plate(frost::Plate::new(px(0.0), Grade::Light))),
        )
        .child(div().absolute().inset_0().bg(night()))
}
