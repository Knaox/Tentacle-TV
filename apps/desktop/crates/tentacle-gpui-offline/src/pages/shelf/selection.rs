//! LA SÉLECTION de ce qui est là : cocher des affiches ou des épisodes, tout, les déjà vus ; puis les retirer, ou
//! poser « Supprimer après visionnage ». Les règles sont celles du moteur (`offline/rules/catalog/selection.rs` :
//! ce qui n'est plus là sort de la sélection, « tout » complète une sélection partielle). Un retrait se confirme.
use gpui::Context;
use tentacle_core::offline::rules::catalog::{
    OfflineSelectionState, prune_selection, selection_state, toggle_all_selection, toggle_selection,
};
use tentacle_gpui_kit::components::{ConfirmSpec, confirm_dialog, modal};
use tentacle_gpui_kit::{engine, i18n, t};

use super::Shelf;
use super::model::Sort;
use super::tile::Picked;
use crate::ask::{self, Gesture};

fn ids(files: &[i64]) -> Vec<f64> {
    files.iter().map(|id| *id as f64).collect()
}

/// « Tout sélectionner » d'un GROUPE : ses lignes toutes, ou aucune si elles l'étaient déjà ; les lignes cochées
/// hors du groupe restent. PUR.
fn group_toggled(selection: &[f64], group: &[f64]) -> Vec<f64> {
    let others = selection.iter().copied().filter(|id| !group.contains(id));
    let inside: Vec<f64> = selection.iter().copied().filter(|id| group.contains(id)).collect();
    others.chain(toggle_all_selection(&inside, group)).collect()
}

/// L'état d'un groupe dans la sélection. PUR.
fn picked_of(selection: &[f64], group: &[f64]) -> Picked {
    let inside: Vec<f64> = selection.iter().copied().filter(|id| group.contains(id)).collect();
    match (inside.is_empty(), selection_state(&inside, group)) {
        (true, _) => Picked::None,
        (_, OfflineSelectionState::Totale) => Picked::All,
        _ => Picked::Some,
    }
}

impl Shelf {
    /// La ligne `id` est-elle cochée ? `None` hors du mode sélection.
    pub(super) fn selected(&self, id: i64) -> Option<bool> {
        (self.selection.as_ref()).map(|selection| selection.contains(&(id as f64)))
    }

    /// L'état d'une série ; `None` hors du mode.
    pub(super) fn picked(&self, files: &[i64]) -> Option<Picked> {
        (self.selection.as_ref()).map(|selection| picked_of(selection, &ids(files)))
    }

    pub(super) fn prune(&mut self, present: &[i64]) {
        if let Some(selection) = self.selection.as_mut() {
            *selection = prune_selection(selection, &ids(present));
        }
    }

    pub(super) fn toggle(&mut self, id: i64, cx: &mut Context<Self>) {
        if let Some(selection) = self.selection.as_mut() {
            *selection = toggle_selection(selection, id as f64);
            cx.notify();
        }
    }

    pub(super) fn toggle_group(&mut self, files: &[i64], cx: &mut Context<Self>) {
        if let Some(selection) = self.selection.as_mut() {
            *selection = group_toggled(selection, &ids(files));
            cx.notify();
        }
    }

    pub(super) fn set_selecting(&mut self, on: bool, cx: &mut Context<Self>) {
        self.selection = on.then(Vec::new);
        self.menu = false;
        cx.notify();
    }

    /// « 4 titres déjà vus, 12 Gio à récupérer » : la sélection s'ouvre, eux cochés.
    pub(super) fn pick_watched(&mut self, cx: &mut Context<Self>) {
        self.selection = Some(ids(&self.model.watched));
        cx.notify();
    }

    /// Le disque est plein : les plus gros d'abord, rien de coché.
    pub fn make_room(&mut self, cx: &mut Context<Self>) {
        self.set_selecting(true, cx);
        self.set_sort(Sort::Size, cx);
    }

    fn chosen(&self) -> Vec<i64> {
        self.selection.iter().flatten().map(|id| *id as i64).collect()
    }

    /// « Supprimer après visionnage » sur toute la sélection ; `None` : jamais.
    pub(super) fn auto_delete(&mut self, delay: Option<i64>, cx: &mut Context<Self>) {
        self.menu = false;
        cx.notify();
        let (files, client, queue) = (self.chosen(), engine::client(cx), self.queue.clone());
        cx.spawn(async move |_, cx| {
            for file_id in files {
                ask::set_auto_delete(client.clone(), file_id, delay).await;
            }
            queue.update(cx, |queue, cx| queue.reload(cx));
        })
        .detach();
    }

    /// Retire la sélection, après confirmation ; la barre se referme.
    pub(super) fn remove_selection(&mut self, cx: &mut Context<Self>) {
        let files = self.chosen();
        if files.is_empty() {
            return;
        }
        let spec = ConfirmSpec {
            title: t!("downloads:bulkDeleteConfirmTitle", count = files.len()).into(),
            message: i18n::tr("downloads:bulkDeleteConfirmMessage").into(),
            confirm: i18n::tr("downloads:deleteConfirm").into(),
            cancel: i18n::tr("common:cancel").into(),
            danger: true,
        };
        let (shelf, queue) = (cx.weak_entity(), self.queue.clone());
        confirm_dialog(cx, spec, move |dialog, _, cx| {
            dialog.update(cx, |dialog, cx| dialog.set_pending(true, cx)).ok();
            let (client, files) = (engine::client(cx), files.clone());
            let (shelf, queue) = (shelf.clone(), queue.clone());
            cx.spawn(async move |cx| {
                for file_id in files {
                    ask::gesture(client.clone(), file_id, Gesture::Remove).await;
                }
                cx.update(|cx| {
                    modal::close(cx);
                    shelf.update(cx, |shelf, cx| shelf.set_selecting(false, cx)).ok();
                    queue.update(cx, |queue, cx| queue.reload(cx));
                });
            })
            .detach();
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tout_selectionner_une_serie_garde_le_reste() {
        // Une série à moitié cochée se complète ; le film coché ailleurs reste.
        assert_eq!(group_toggled(&[9.0, 1.0], &[1.0, 2.0]), vec![9.0, 1.0, 2.0]);
        // Entière, elle se vide ; le reste demeure.
        assert_eq!(group_toggled(&[9.0, 1.0, 2.0], &[1.0, 2.0]), vec![9.0]);
        assert_eq!(group_toggled(&[], &[3.0]), vec![3.0]);
    }

    #[test]
    fn une_serie_dit_si_elle_est_cochee_en_partie() {
        assert_eq!(picked_of(&[9.0], &[1.0, 2.0]), Picked::None);
        assert_eq!(picked_of(&[9.0, 1.0], &[1.0, 2.0]), Picked::Some);
        assert_eq!(picked_of(&[2.0, 1.0], &[1.0, 2.0]), Picked::All);
    }
}
