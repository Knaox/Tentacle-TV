//! La BIBLIOTHÈQUE comme hôte du mode suppression (`crate::deletion`) — `useLibraryDeletionMode` : le
//! droit dans CETTE bibliothèque, le relevé de la bibliothèque filtrée ENTIÈRE (l'état de la barre),
//! et la pastille « Sélectionner » / « Terminer » posée dans la barre d'outils.
use std::rc::Rc;

use gpui::{App, Context, WeakEntity, div, prelude::*, px};
use tentacle_client::DeletionScope;
use tentacle_gpui_kit::components::tip;
use tentacle_gpui_kit::cards::TitleCard;
use tentacle_gpui_kit::{Icon, i18n, icon};

use super::LibraryPage;
use super::bar::{Slot, toolbar};
use crate::deletion::{Deletion, DeletionHost, DeletionOps};

impl DeletionHost for LibraryPage {
    fn deletion(&self) -> &Deletion {
        &self.deletion
    }

    fn deletion_mut(&mut self) -> &mut Deletion {
        &mut self.deletion
    }

    fn deletion_scope(&self, _: &App) -> Option<DeletionScope> {
        Some(DeletionScope::Browse {
            library_id: self.id.clone(),
            state: Box::new(super::sort::wire(&self.state)),
        })
    }

    /// Les cartes parties quittent la grille, et le nombre de la bannière.
    fn forget_cards(&mut self, removed: &[String], cx: &mut Context<Self>) {
        self.cards
            .retain(|card| !removed.contains(&card.read(cx).model().item.id));
        self.total = (self.total - removed.len() as i64).max(0);
        self.arrange(cx);
    }

    /// L'ordre de l'écran, pour la plage (Maj + clic) : la couleur ne range qu'ici.
    fn shown_order(&self, cx: &App) -> Option<Vec<String>> {
        let id = |card: &gpui::Entity<TitleCard>| card.read(cx).model().item.id.clone();
        self.by_color().then(|| self.shelf.shown.iter().map(id).collect())
    }

    /// La pastille vit dans la barre : elle se redessine avec le mode.
    fn deletion_toggled(&mut self, cx: &mut Context<Self>) {
        self.bar.update(cx, |_, cx| cx.notify());
    }
}

/// La pastille « Sélectionner » / « Terminer » de la barre (`chipCls`) : l'emplacement des actions de la
/// barre, posé une fois le droit connu (sans lui, rien ne paraît).
pub(super) fn select_slot(page: WeakEntity<LibraryPage>) -> Slot {
    Rc::new(move |_, cx| {
        let Some(active) = page.upgrade().map(|page| page.read(cx).deletion.active) else {
            return div().into_any_element();
        };
        let page = page.clone();
        toolbar::chip("library.select", active)
            .child(icon(Icon::CheckSquare, px(17.0), toolbar::chip_ink(active)))
            .child(i18n::tr(if active {
                "libraryDelete:done"
            } else {
                "libraryDelete:select"
            }))
            .tooltip(tip(i18n::tr("libraryDelete:selectHint")))
            .on_click(move |_, _, cx| {
                let _ = page.update(cx, |page, cx| {
                    if page.deletion.active {
                        page.exit_deletion(cx);
                    } else {
                        page.enter_deletion(cx);
                    }
                });
            })
            .into_any_element()
    })
}
