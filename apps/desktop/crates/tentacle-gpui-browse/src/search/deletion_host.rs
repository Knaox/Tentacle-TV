//! La RECHERCHE comme hôte du mode suppression (`crate::deletion`) — `useSearchDeletionMode` : sur les
//! onglets Films et Séries, où la grille montre tous les résultats ; permis si le compte peut supprimer
//! QUELQUE PART, chaque titre jugé par Jellyfin au relevé. « Tout sélectionner » couvre les résultats
//! affichés ; le serveur en plafonne le nombre, et la barre le dit quand il y en a davantage.
//!
//! Écart : pas sur l'onglet Épisodes (la grille du bureau y montre des vignettes, l'anneau suppose une
//! affiche).
use gpui::{App, Context, Entity};
use tentacle_client::DeletionScope;
use tentacle_gpui_kit::cards::TitleCard;
use tentacle_gpui_kit::t;

use super::SearchPage;
use super::header::SearchTab;
use crate::deletion::{Deletion, DeletionHost, DeletionOps};

impl SearchPage {
    /// Les cartes de l'onglet où l'on peut supprimer ; `None` ailleurs.
    pub(super) fn deletable_cards(&self) -> Option<&[Entity<TitleCard>]> {
        match self.tab {
            SearchTab::Movies => Some(&self.groups.movies),
            SearchTab::Series => Some(&self.groups.series),
            _ => None,
        }
    }

    /// Une autre recherche, un autre onglet : le mode se referme (sa sélection ne vaut plus).
    pub(super) fn leave_deletion(&mut self, cx: &mut Context<Self>) {
        if self.deletion.active {
            self.exit_deletion(cx);
        }
    }
}

impl DeletionHost for SearchPage {
    fn deletion(&self) -> &Deletion {
        &self.deletion
    }

    fn deletion_mut(&mut self) -> &mut Deletion {
        &mut self.deletion
    }

    fn deletion_scope(&self, cx: &App) -> Option<DeletionScope> {
        let ids = self
            .deletable_cards()?
            .iter()
            .map(|card| card.read(cx).model().item.id.clone())
            .collect();
        Some(DeletionScope::Ids { ids })
    }

    fn forget_cards(&mut self, removed: &[String], cx: &mut Context<Self>) {
        let gone = |card: &Entity<TitleCard>| removed.contains(&card.read(cx).model().item.id);
        for group in [
            &mut self.groups.movies,
            &mut self.groups.series,
            &mut self.groups.collections,
            &mut self.groups.episodes,
        ] {
            group.retain(|card| !gone(card));
        }
    }

    /// « Seuls les 60 premiers résultats sont proposés sur 214 » (`searchCapped`).
    fn deletion_note(&self) -> Option<String> {
        let totals = self.shown.as_ref()?.totals;
        let (shown, total) = match self.tab {
            SearchTab::Movies => (self.groups.movies.len(), totals[0]?),
            SearchTab::Series => (self.groups.series.len(), totals[1]?),
            _ => return None,
        };
        (total > shown as i64).then(|| t!("libraryDelete:searchCapped", shown = shown, total = total))
    }
}
