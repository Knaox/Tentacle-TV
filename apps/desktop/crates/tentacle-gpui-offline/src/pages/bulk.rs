//! LA SÉLECTION de la page des titres gardés (I-19) — `DownloadsBulkBar.tsx` de la référence : hors
//! sélection, un seul bouton « Sélectionner » (une suppression en masse ne se trouve jamais sous le
//! curseur par accident) ; en sélection, « Tout sélectionner », le compte, « Supprimer la sélection »
//! et « Annuler la sélection ». Chaque section (les films, une série) a son « Tout sélectionner ». Les
//! règles sont celles du moteur (`offline/rules/catalog/selection.rs` : une ligne disparue sort de la
//! sélection, « tout » complète une sélection partielle). La suppression se confirme (Entrée valide).
use gpui::{AnyElement, Context, Div, MouseDownEvent, SharedString, div, prelude::*, px};
use tentacle_core::offline::rules::catalog::{
    OfflineSelectionState, prune_selection, selection_state, toggle_all_selection, toggle_selection,
};
use tentacle_gpui_kit::components::{
    Button, ButtonSize, ButtonVariant, ConfirmSpec, MenuItem, confirm_dialog, dropdown, menu, modal, tip,
};
use tentacle_gpui_kit::{Icon, engine, i18n, icon, t, theme};

use super::downloads::DownloadsPage;
use crate::ask::{self, Gesture};
use crate::keep::parts::DELAYS;

fn ids(files: &[i64]) -> Vec<f64> {
    files.iter().map(|id| *id as f64).collect()
}

/// « Tout sélectionner » d'un GROUPE (`toggleAllSelection` restreint à lui) : ses lignes toutes, ou
/// aucune si elles l'étaient déjà ; les lignes cochées hors du groupe restent.
fn group_toggled(selection: &[f64], group: &[f64]) -> Vec<f64> {
    let others = selection.iter().copied().filter(|id| !group.contains(id));
    let inside: Vec<f64> = selection.iter().copied().filter(|id| group.contains(id)).collect();
    others.chain(toggle_all_selection(&inside, group)).collect()
}

impl DownloadsPage {
    /// La ligne `id` est-elle cochée ? `None` hors du mode sélection.
    pub(super) fn selected(&self, id: i64) -> Option<bool> {
        self.selection
            .as_ref()
            .map(|selection| selection.contains(&(id as f64)))
    }

    /// La liste a changé : ce qui n'y est plus sort de la sélection (`pruneSelection`).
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

    /// « Tout sélectionner » d'un groupe (la page, ou une section) : tout, ou rien s'il l'était déjà —
    /// sans toucher aux lignes cochées hors du groupe.
    pub(super) fn toggle_group(&mut self, files: &[i64], cx: &mut Context<Self>) {
        let Some(selection) = self.selection.as_mut() else {
            return;
        };
        *selection = group_toggled(selection, &ids(files));
        cx.notify();
    }

    fn set_selecting(&mut self, on: bool, cx: &mut Context<Self>) {
        self.selection = on.then(Vec::new);
        self.bulk_menu = false;
        cx.notify();
    }

    /// « Supprimer après visionnage » appliqué à toute la sélection (`onAutoDelete`) ; `None` : jamais.
    fn auto_delete_selection(&mut self, delay: Option<i64>, cx: &mut Context<Self>) {
        self.bulk_menu = false;
        cx.notify();
        let files: Vec<i64> = self.selection.iter().flatten().map(|id| *id as i64).collect();
        let client = engine::client(cx);
        cx.spawn(async move |page, cx| {
            for file_id in files {
                ask::set_auto_delete(client.clone(), file_id, delay).await;
            }
            page.update(cx, |page, cx| page.reload(cx)).ok();
        })
        .detach();
    }

    /// « Supprimer la sélection » : la confirmation, puis chaque fichier retiré, la sélection refermée.
    fn delete_selection(&mut self, cx: &mut Context<Self>) {
        let files: Vec<i64> = self.selection.iter().flatten().map(|id| *id as i64).collect();
        if files.is_empty() {
            return;
        }
        let spec = ConfirmSpec {
            title: t!("downloads:bulkDeleteConfirmTitle", count = files.len()).into(),
            message: i18n::tr("downloads:bulkDeleteConfirmMessage").into(),
            confirm: i18n::tr("downloads:bulkDelete").into(),
            cancel: i18n::tr("common:cancel").into(),
            danger: true,
        };
        let page = cx.weak_entity();
        confirm_dialog(cx, spec, move |dialog, _, cx| {
            dialog.update(cx, |dialog, cx| dialog.set_pending(true, cx)).ok();
            let (client, files, page) = (engine::client(cx), files.clone(), page.clone());
            cx.spawn(async move |cx| {
                for file_id in files {
                    ask::gesture(client.clone(), file_id, Gesture::Remove).await;
                }
                cx.update(|cx| {
                    modal::close(cx);
                    page.update(cx, |page, cx| {
                        page.set_selecting(false, cx);
                        page.reload(cx);
                    })
                    .ok();
                });
            })
            .detach();
        });
    }
}

/// « Sélectionner », à droite du titre de la page ; rien en sélection, ni sans titre à cocher.
pub(super) fn select_button(page: &DownloadsPage, files: &[i64], cx: &mut Context<DownloadsPage>) -> Option<Button> {
    (page.selection.is_none() && !files.is_empty()).then(|| {
        Button::new("offline.select", i18n::tr("downloads:selectMode"))
            .icon(Icon::CheckSquare)
            .on_click(cx.listener(|page, _, _, cx| page.set_selecting(true, cx)))
    })
}

/// La barre des gestes groupés, en sélection ; `files` : les lignes qu'on peut cocher.
pub(super) fn bar(page: &DownloadsPage, files: &[i64], cx: &mut Context<DownloadsPage>) -> Option<Div> {
    let selection = page.selection.as_ref()?;
    let p = theme::palette();
    let all = selection_state(selection, &ids(files)) == OfflineSelectionState::Totale;
    let count = selection.len();
    let every: Vec<i64> = files.to_vec();
    Some(
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.0))
            .py(px(10.0))
            .px(px(12.0))
            .rounded(px(18.0))
            .bg(p.surface_2)
            .child(
                Button::new(
                    "offline.select.all",
                    i18n::tr(if all {
                        "downloads:selectNone"
                    } else {
                        "downloads:selectAll"
                    }),
                )
                .variant(ButtonVariant::Soft)
                .size(ButtonSize::Small)
                .on_click(cx.listener(move |page, _, _, cx| page.toggle_group(&every, cx))),
            )
            .child(
                div()
                    .px(px(6.0))
                    .text_size(px(14.0))
                    .font_weight(theme::WEIGHT_SEMIBOLD)
                    .text_color(p.text_primary)
                    .child(t!("downloads:selectedCount", count = count)),
            )
            .child(
                div()
                    .ml_auto()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .when(count > 0, |actions| actions.child(auto_delete(page, cx)))
                    .child(
                        Button::new("offline.select.delete", i18n::tr("downloads:bulkDelete"))
                            .variant(ButtonVariant::Danger)
                            .size(ButtonSize::Small)
                            .icon(Icon::Trash)
                            .disabled(count == 0)
                            .on_click(cx.listener(|page, _, _, cx| page.delete_selection(cx))),
                    )
                    .child(
                        Button::new("offline.select.cancel", i18n::tr("downloads:selectCancel"))
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Small)
                            .on_click(cx.listener(|page, _, _, cx| page.set_selecting(false, cx))),
                    ),
            ),
    )
}

/// « Supprimer après visionnage » de la sélection (`AutoDeleteSelect compact`) : la barre n'AFFICHE
/// aucun réglage commun (les lignes retenues peuvent en avoir cinq), elle en APPLIQUE un.
fn auto_delete(page: &DownloadsPage, cx: &mut Context<DownloadsPage>) -> Div {
    let p = theme::palette();
    let trigger = div()
        .id("offline.select.autodelete")
        .flex()
        .items_center()
        .gap(px(8.0))
        .h(px(36.0))
        .px(px(14.0))
        .rounded(theme::RADIUS_PILL)
        .bg(p.fill_medium)
        .text_size(px(13.0))
        .text_color(p.text_primary)
        .cursor_pointer()
        .tooltip(tip(i18n::tr("downloads:autoDeleteAfterWatch")))
        .child(i18n::tr("downloads:autoDeleteAfterWatch"))
        .child(icon(Icon::CaretDownBold, px(12.0), p.text_secondary))
        .on_click(cx.listener(|page, _, _, cx| {
            page.bulk_menu = !page.bulk_menu;
            cx.notify();
        }));
    let mut list = menu().child(
        MenuItem::new("offline.select.autodelete.off", i18n::tr("downloads:autoDeleteOff"))
            .on_click(cx.listener(|page, _, _, cx| page.auto_delete_selection(None, cx))),
    );
    for (minutes, key) in DELAYS {
        list = list.child(
            MenuItem::new(
                SharedString::from(format!("offline.select.autodelete.{minutes}")),
                i18n::tr(key),
            )
            .on_click(cx.listener(move |page, _, _, cx| page.auto_delete_selection(Some(minutes), cx))),
        );
    }
    let close = cx.listener(|page: &mut DownloadsPage, _: &MouseDownEvent, _, cx| {
        page.bulk_menu = false;
        cx.notify();
    });
    dropdown("offline.select.autodelete.menu", page.bulk_menu, trigger, list, close)
}

/// Le « Tout sélectionner » d'une section (les films, une série), en sélection seulement.
pub(super) fn section_toggle(
    page: &DownloadsPage,
    key: &str,
    files: Vec<i64>,
    cx: &mut Context<DownloadsPage>,
) -> Option<AnyElement> {
    let selection = page.selection.as_ref()?;
    let all = selection_state(selection, &ids(&files)) == OfflineSelectionState::Totale;
    Some(
        Button::new(
            SharedString::from(format!("offline.select.section.{key}")),
            i18n::tr(if all {
                "downloads:selectNone"
            } else {
                "downloads:selectAll"
            }),
        )
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::Small)
        .on_click(cx.listener(move |page, _, _, cx| page.toggle_group(&files, cx)))
        .into_any_element(),
    )
}

#[cfg(test)]
mod tests {
    use super::group_toggled;

    #[test]
    fn tout_selectionner_une_serie_garde_le_reste() {
        // Une série à moitié cochée se complète ; le film coché ailleurs reste.
        assert_eq!(group_toggled(&[9.0, 1.0], &[1.0, 2.0]), vec![9.0, 1.0, 2.0]);
        // Entière, elle se vide ; le reste demeure.
        assert_eq!(group_toggled(&[9.0, 1.0, 2.0], &[1.0, 2.0]), vec![9.0]);
        assert_eq!(group_toggled(&[], &[3.0]), vec![3.0]);
    }
}
