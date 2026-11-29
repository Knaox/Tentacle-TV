//! LE BILAN d'une suppression — `DeletionSummaryView` : ce qui est parti (et ce qui l'était déjà),
//! puis NOMMÉMENT ce qui ne l'est pas — refusé par Jellyfin, serveur muet, jamais tenté (arrêt) —, et
//! « Réessayer ces titres » pour les deux derniers.
use gpui::{Context, Div, div, prelude::*, px};
use tentacle_client::{DeletableEntry, DeletionSummary};
use tentacle_gpui_kit::components::{Button, ButtonVariant};
use tentacle_gpui_kit::theme::{self, TextScaleExt, WEIGHT_MEDIUM};
use tentacle_gpui_kit::{Icon, i18n, icon, t};

use super::dialog::{DeleteDialog, buttons, title_list};
use super::{DeletionHost, DeletionRun};

impl<V: DeletionHost> DeleteDialog<V> {
    pub(super) fn summary(&self, frozen: &[DeletableEntry], summary: &DeletionSummary, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let deleted = summary.removed.len().saturating_sub(summary.gone.len());
        let retryable: Vec<String> = summary.failed.iter().chain(&summary.skipped).cloned().collect();
        let complete = summary.forbidden.is_empty() && retryable.is_empty();
        let name_of = |id: &String| {
            let name = frozen
                .iter()
                .find(|entry| &entry.id == id)
                .map_or_else(|| id.clone(), |entry| entry.name.clone());
            (name, None)
        };
        let outcome = |key: &str, ids: &[String]| {
            (!ids.is_empty()).then(|| {
                let names: Vec<(String, Option<String>)> = ids.iter().map(name_of).collect();
                div()
                    .mt(px(12.0))
                    .child(
                        div()
                            .text_size(px(14.0))
                            .font_weight(WEIGHT_MEDIUM)
                            .text_color(p.text_primary)
                            .child(t!(key, count = ids.len())),
                    )
                    .child(title_list(&names).mt(px(6.0)).pl(px(4.0)))
            })
        };
        let mut said = if deleted > 0 {
            t!("libraryDelete:removed", count = deleted)
        } else {
            i18n::tr("libraryDelete:removedNone")
        };
        if !summary.gone.is_empty() {
            said = format!("{said} {}", t!("libraryDelete:gone", count = summary.gone.len()));
        }
        let (glyph, ink) = if complete {
            (Icon::CheckCircle, p.status_success_fg)
        } else {
            (Icon::WarningCircle, p.status_warning_fg)
        };
        let title = i18n::tr(if complete {
            "libraryDelete:doneTitle"
        } else {
            "libraryDelete:partialTitle"
        });
        div()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .child(icon(glyph, px(24.0), ink))
                    .child(
                        div()
                            .text_scale(theme::HEADING_2)
                            .text_color(p.text_primary)
                            .child(title),
                    ),
            )
            .child(
                div()
                    .mt(px(12.0))
                    .text_size(px(14.0))
                    .text_color(p.text_secondary)
                    .child(said),
            )
            .children(outcome("libraryDelete:forbidden", &summary.forbidden))
            .children(outcome("libraryDelete:failed", &summary.failed))
            .children(outcome("libraryDelete:skipped", &summary.skipped))
            .child(
                buttons()
                    .when(!retryable.is_empty(), |row| {
                        row.child(
                            Button::new("library.delete.retry-titles", i18n::tr("libraryDelete:retry"))
                                .variant(ButtonVariant::Ghost)
                                .on_click(cx.listener(move |dialog, _, _, cx| {
                                    let ids = retryable.clone();
                                    dialog.act(cx, move |page, cx| page.run_deletion(ids, cx));
                                })),
                        )
                    })
                    .child(
                        Button::new("library.delete.close", i18n::tr("libraryDelete:close"))
                            .variant(ButtonVariant::Ghost)
                            .on_click(
                                cx.listener(|dialog, _, _, cx| dialog.act(cx, |page, cx| page.close_confirmation(cx))),
                            ),
                    ),
            )
    }
}
