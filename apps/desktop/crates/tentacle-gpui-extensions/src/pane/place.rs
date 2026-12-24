//! LA PLACE d'un volet : une page de la coquille va d'un bord à l'autre de la fenêtre (sa scène passe sous la
//! colonne) et pose elle-même ses gouttières ; montée chez un hôte ou dans une feuille, elle n'en a pas.
use gpui::{Context, Div, Pixels, Window, div, prelude::*, px};
use tentacle_client::{ViewDocument, ViewWidth};
use tentacle_gpui_kit::page;

use super::Pane;

/// Les colonnes d'une page qui ne prend pas toute la largeur (`width` de la vue).
const MEDIUM: f32 = 880.0;
const NARROW: f32 = 560.0;

/// Les gouttières d'un volet, à cette image.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Gutters {
    pub left: Pixels,
    pub right: Pixels,
}

impl Pane {
    /// Ce volet est-il une PAGE de la coquille (ni une feuille, ni la page d'un hôte) ?
    pub(crate) fn is_page(&self, cx: &Context<Self>) -> bool {
        self.stack.upgrade().is_some_and(|stack| stack.read(cx).is_page())
    }

    pub(crate) fn gutters(&self, cx: &Context<Self>) -> Gutters {
        if !self.is_page(cx) {
            return Gutters::default();
        }
        Gutters {
            left: page::bleed() + page::PAD_LEFT,
            right: page::bleed_right() + page::PAD_RIGHT,
        }
    }

    /// La largeur du contenu : celle que la vue demande, bornée à la page.
    pub(crate) fn content_width(&self, doc: &ViewDocument, window: &Window) -> Pixels {
        let whole = page::width(window) - page::PAD_LEFT - page::PAD_RIGHT;
        match doc.width {
            Some(ViewWidth::Medium) => whole.min(px(MEDIUM)),
            Some(ViewWidth::Narrow) => whole.min(px(NARROW)),
            Some(ViewWidth::Wide) | None => whole,
        }
    }
}

/// Un bloc entre les gouttières de sa page.
pub(crate) fn framed(gutters: Gutters) -> Div {
    div().w_full().pl(gutters.left).pr(gutters.right)
}
