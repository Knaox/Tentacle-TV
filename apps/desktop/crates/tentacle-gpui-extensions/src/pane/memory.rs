//! LA MÉMOIRE d'une page : l'onglet, les filtres, la période, les pages déjà lues d'une grille sans fin — rendus
//! quand on REVIENT sur elle (`comeback`), avec la hauteur que la coquille rend seule. Une visite neuve repart de
//! l'adresse.
use std::collections::{BTreeMap, HashMap};

use gpui::{App, Context};
use tentacle_gpui_kit::comeback;

use super::ui::MoreState;
use super::{Pane, PaneKind};

const STATE: &str = "extension.state";
const MORE: &str = "extension.more";

/// Les pages lues, et l'état de la vue auquel elles appartiennent.
type Read = (BTreeMap<String, String>, HashMap<String, MoreState>);

/// L'état que cette visite avait laissé.
pub(crate) fn kept_state(cx: &App) -> Option<BTreeMap<String, String>> {
    comeback::kept(STATE, cx)
}

impl Pane {
    fn remembers(&self, cx: &Context<Self>) -> bool {
        self.kind != PaneKind::Sheet && self.is_page(cx)
    }

    pub(crate) fn keep_state(&self, state: &BTreeMap<String, String>, cx: &mut Context<Self>) {
        if self.remembers(cx) {
            comeback::keep(STATE, state.clone(), cx);
        }
    }

    pub(crate) fn keep_more(&self, cx: &mut Context<Self>) {
        if self.remembers(cx) {
            comeback::keep(MORE, (self.state(), self.ui.more.clone()), cx);
        }
    }

    /// Les pages déjà lues, si la vue renaît dans le même état.
    pub(super) fn recall_more(&mut self, cx: &mut Context<Self>) {
        if matches!(self.kind, PaneKind::Page | PaneKind::Stacked)
            && let Some((state, more)) = comeback::kept::<Read>(MORE, cx)
            && state == self.state()
        {
            self.ui.more = more;
        }
    }
}
