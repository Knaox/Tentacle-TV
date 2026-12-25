//! LES RANGÉES SE MONTENT À MESURE QU'ON APPROCHE : un serveur de trente bibliothèques a trente « Derniers ajouts », et
//! l'accueil ne demande pas trente rangées pour en montrer deux. Les premières d'abord ; les suivantes, quelques-unes à
//! la fois, avant qu'on y arrive. Ce qu'on a déroulé le reste quand on revient sur la page.
use std::cell::Cell;

use gpui::{Context, IntoElement, Pixels, canvas, px};
use tentacle_gpui_kit::{carry, comeback, page};

use super::HomePage;

/// Jusqu'à tant de rangées « Derniers ajouts », chacune montre tout ce que le moteur donne ; au-delà, `FEWER` cartes,
/// et « Tout voir » pour la suite. L'ordre et les rangées sont ceux des réglages : rien n'est déplacé ni éteint.
const PLENTY: usize = 5;
const FEWER: usize = 12;

/// Combien de cartes montre une rangée « Derniers ajouts », quand l'accueil en a `rows`. PUR.
pub(super) fn cards(rows: usize) -> usize {
    if rows > PLENTY { FEWER } else { usize::MAX }
}

const FIRST: usize = 5;
const MORE: usize = 3;
/// La suite se monte quand la fin est à moins de ceci de l'écran.
const NEAR: Pixels = px(900.0);
const KEPT: &str = "home.rows";

pub(super) struct Few {
    shown: usize,
    /// Combien la page en a.
    all: Cell<usize>,
}

impl Few {
    pub fn new(cx: &mut Context<HomePage>) -> Self {
        Self {
            shown: comeback::kept::<usize>(KEPT, cx).unwrap_or(FIRST).max(FIRST),
            all: Cell::new(0),
        }
    }

    /// Celles qu'on monte.
    pub fn take<'a, T: 'a>(&self, rows: impl Iterator<Item = &'a T>) -> impl Iterator<Item = &'a T> {
        let rows: Vec<&T> = rows.collect();
        self.all.set(rows.len());
        rows.into_iter().take(self.shown)
    }

    /// Elles y sont toutes.
    pub fn whole(&self) -> bool {
        self.shown >= self.all.get()
    }

    /// À poser à la fin de celles qui y sont : on en approche, les suivantes viennent.
    pub fn more(&self, cx: &mut Context<HomePage>) -> Option<impl IntoElement + use<>> {
        if self.whole() {
            return None;
        }
        let home = cx.weak_entity();
        let watch = canvas(
            move |bounds, window, cx| {
                carry::bound(bounds, super::far::within(NEAR, window), window);
                if bounds.top() > page::height(window) + NEAR {
                    return;
                }
                // Après cette image : la page se dessine.
                cx.defer(move |cx| {
                    let _ = home.update(cx, |home, cx| {
                        home.few.shown += MORE;
                        comeback::keep(KEPT, home.few.shown, cx);
                        cx.notify();
                    });
                });
            },
            |_, _, _, _| {},
        );
        Some(gpui::Styled::h(gpui::Styled::w_full(watch), px(1.0)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn many_libraries_make_shorter_rows() {
        assert_eq!((cards(1), cards(5)), (usize::MAX, usize::MAX));
        assert_eq!((cards(6), cards(30)), (12, 12));
    }
}
