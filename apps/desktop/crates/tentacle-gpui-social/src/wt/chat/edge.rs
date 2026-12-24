//! AU BORD DU FIL, UN MESSAGE NE SE COUPE PAS : ce qui dépasse à peine — le bas d'une bulle, un filet de couleur sous
//! l'écran — s'efface à mesure qu'il sort, et revient entier dès qu'il a sa place. Un long message, une image : on en lit
//! ce qui se voit.
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{Bounds, Context, Div, IntoElement, ParentElement, Pixels, Styled, canvas, div};

use super::Chat;

/// Ce qu'on voit de chaque ligne, relevé à la mise en place ; absente, elle est entière.
pub(super) type Seen = Rc<RefCell<HashMap<String, f32>>>;

/// En deçà de tant de points visibles, une ligne plus haute se lit encore : elle ne s'efface qu'ensuite.
const READS: f32 = 46.0;

/// L'opacité d'une ligne `(haut, bas)` dans un fil `(haut, bas)`. PUR.
fn seen((top, bottom): (f32, f32), thread: (f32, f32)) -> f32 {
    let whole = (bottom - top).min(READS);
    if whole <= 0.0 {
        return 1.0;
    }
    let shown = bottom.min(thread.1) - top.max(thread.0);
    // Aux deux tiers, elle est là ; au tiers, elle n'y est plus.
    let t = ((shown / whole - 0.34) / 0.4).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Chat {
    /// Une ligne du fil, effacée tant que le bord la coupe.
    pub(super) fn whole(&self, key: &str, line: impl IntoElement, cx: &mut Context<Self>) -> Div {
        let opacity = self.edge.borrow().get(key).copied().unwrap_or(1.0);
        let (edge, me, key) = (self.edge.clone(), cx.weak_entity(), key.to_owned());
        let ends = |bounds: Bounds<Pixels>| (f32::from(bounds.top()), f32::from(bounds.bottom()));
        let probe = canvas(
            move |bounds, window, cx| {
                let now = seen(ends(bounds), ends(window.content_mask().bounds));
                if (now - opacity).abs() < 0.02 {
                    return;
                }
                edge.borrow_mut().insert(key, now);
                cx.defer(move |cx| {
                    let _ = me.update(cx, |_, cx| cx.notify());
                });
            },
            |_, _, _, _| {},
        );
        div()
            .relative()
            // Les marges de la ligne restent les siennes.
            .flex()
            .flex_col()
            .opacity(opacity)
            .child(probe.absolute().size_full())
            .child(line)
    }
}

#[cfg(test)]
mod tests {
    use super::seen;

    #[test]
    fn a_sliver_of_a_message_is_not_shown_and_a_long_one_is() {
        let thread = (100.0, 300.0);
        assert_eq!(seen((120.0, 160.0), thread), 1.0);
        // Un filet en haut, puis en bas.
        assert_eq!(seen((62.0, 104.0), thread), 0.0);
        assert_eq!(seen((292.0, 340.0), thread), 0.0);
        let half = seen((80.0, 120.0), thread);
        assert!(half > 0.2 && half < 0.6, "{half}");
        // Un message de vingt lignes dont on voit la moitié.
        assert_eq!(seen((-200.0, 220.0), thread), 1.0);
    }
}
