//! LE CLAVIER dans la bande des saisons — `SeasonTabs.tsx` (`onKeyDown`, `reveal`) : Tab entre sur
//! la bande, ← → (Début, Fin) passent d'une saison à l'autre sans l'ouvrir (activation manuelle :
//! parcourir ne charge rien), la saison visée est cerclée (`--border-focus`) et ramenée au centre si
//! elle est sous un bord fondu ; Entrée ou Espace l'ouvre.
use gpui::{Context, KeyDownEvent, point, px};

use super::MediaPage;
use super::strip::{EDGE, PROBES};

/// Où la bande doit se poser pour montrer cet onglet en entier, hors des bords fondus (`reveal`) ;
/// `None` : il l'est déjà. Les places sont relatives au début de la bande.
pub fn reveal_offset(tab_left: f32, tab_width: f32, scroll_left: f32, visible: f32) -> Option<f32> {
    let right = tab_left + tab_width;
    if tab_left >= scroll_left + EDGE && right <= scroll_left + visible - EDGE {
        return None;
    }
    Some((tab_left - (visible - tab_width) / 2.0).max(0.0))
}

impl MediaPage {
    /// Une touche dans la bande ; `count` saisons, `open` : la saison affichée.
    pub(crate) fn season_key(
        &mut self,
        event: &KeyDownEvent,
        ids: &[String],
        open: Option<usize>,
        cx: &mut Context<Self>,
    ) {
        if ids.is_empty() {
            return;
        }
        let last = ids.len() - 1;
        let from = self.seasons.cursor.or(open).unwrap_or(0);
        let next = match event.keystroke.key.as_str() {
            "right" => (from + 1).min(last),
            "left" => from.saturating_sub(1),
            "home" => 0,
            "end" => last,
            "enter" | "space" => {
                self.seasons.cursor = None;
                self.pick_season(ids[from].clone(), cx);
                cx.stop_propagation();
                return;
            }
            _ => return,
        };
        cx.stop_propagation();
        self.seasons.cursor = Some(next);
        let strip = &self.seasons.strip.scroll;
        if let Some(tab) = strip.bounds_for_item(next + PROBES) {
            let view = strip.bounds();
            let scroll_left = -f32::from(strip.offset().x);
            let left = f32::from(tab.origin.x - view.origin.x) + scroll_left;
            if let Some(target) =
                reveal_offset(left, f32::from(tab.size.width), scroll_left, f32::from(view.size.width))
            {
                let range = f32::from(strip.max_offset().x);
                strip.set_offset(point(px(-target.min(range)), px(0.0)));
            }
        }
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_onglet_sous_un_bord_revient_au_centre_et_un_onglet_visible_ne_bouge_pas() {
        assert_eq!(reveal_offset(300.0, 100.0, 0.0, 1000.0), None);
        assert_eq!(reveal_offset(950.0, 100.0, 0.0, 1000.0), Some(500.0));
        assert_eq!(reveal_offset(10.0, 100.0, 200.0, 1000.0), Some(0.0));
    }
}
