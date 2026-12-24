//! LA CONFIRMATION — `DeleteTitlesDialog`, `DeletionRunViews` : confirmer (combien, lesquels, le
//! disque, l'irréversible), suivre (la jauge, « N sur M », « Arrêter »), lire le bilan (ce qui est
//! parti, et NOMMÉMENT ce qui ne l'est pas, « Réessayer ces titres »). L'état est à la page
//! (`run.rs`) : le dialogue le lit et se redessine avec elle.
use gpui::{Context, Div, Entity, IntoElement, Render, SharedString, Subscription, Window, div, prelude::*, px};
use tentacle_client::DeletableEntry;
use tentacle_gpui_kit::components::{Button, ButtonVariant, dialog};
use tentacle_gpui_kit::theme::{self, WEIGHT_MEDIUM};
use tentacle_gpui_kit::{i18n, t};

use super::run::RunView;
use super::{DeletionHost, DeletionRun};

/// Combien de noms au plus (`confirmationPreview`) : six valent mieux que cinq et « et 1 autre ».
const SHOWN: usize = 5;

/// Les premiers noms, puis combien d'autres.
fn preview<T: Clone>(items: &[T]) -> (Vec<T>, usize) {
    if items.len() <= SHOWN + 1 {
        (items.to_vec(), 0)
    } else {
        (items[..SHOWN].to_vec(), items.len() - SHOWN)
    }
}

/// `TitleList` : des noms (et leur type), puis « et N autres ».
pub(super) fn title_list(items: &[(String, Option<String>)]) -> Div {
    let p = theme::palette();
    let (shown, more) = preview(items);
    div()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .text_size(px(14.0))
        .text_color(p.text_secondary)
        .children(shown.into_iter().enumerate().map(move |(index, (name, kind))| {
            let kind = kind.map(|kind| i18n::tr(&format!("libraryDelete:types.{kind}")));
            div()
                .flex()
                .items_baseline()
                .gap(px(8.0))
                .min_w_0()
                .child(
                    // `title={item.name}` (H-6) : un nom coupé se lit entier au survol.
                    div()
                        .id(("deletion-title", index))
                        .tooltip(tentacle_gpui_kit::components::tip(name.clone()))
                        .truncate()
                        .font_weight(WEIGHT_MEDIUM)
                        .text_color(p.text_primary)
                        .child(name),
                )
                .children(kind.map(|kind| {
                    div()
                        .flex_none()
                        .text_size(px(12.0))
                        .text_color(p.text_tertiary)
                        .child(kind)
                }))
        }))
        .when(more > 0, |list| {
            list.child(
                div()
                    .text_color(p.text_tertiary)
                    .child(t!("libraryDelete:andMore", count = more)),
            )
        })
}

/// La fenêtre (`run.rs` l'ouvre).
pub(super) const WIDTH: f32 = 520.0;

pub struct DeleteDialog<V: DeletionHost> {
    pub(super) page: Entity<V>,
    _page: Subscription,
}

impl<V: DeletionHost> DeleteDialog<V> {
    pub fn new(page: Entity<V>, cx: &mut Context<Self>) -> Self {
        let watch = cx.observe(&page, |_, _, cx| cx.notify());
        Self { page, _page: watch }
    }

    pub(super) fn act(&self, cx: &mut Context<Self>, act: impl FnOnce(&mut V, &mut Context<V>) + 'static) {
        self.page.update(cx, act);
    }

    fn confirm(&self, entries: &[DeletableEntry], cx: &mut Context<Self>) -> Div {
        let count = entries.len();
        let title = match entries {
            [single] => t!("libraryDelete:confirmTitleOne", name = single.name.clone()),
            _ => t!("libraryDelete:confirmTitle", count = count),
        };
        let takes_children = entries
            .iter()
            .any(|entry| matches!(entry.r#type.as_str(), "Series" | "Season"));
        let names: Vec<(String, Option<String>)> = entries
            .iter()
            .map(|entry| (entry.name.clone(), Some(entry.r#type.clone())))
            .collect();
        let ids: Vec<String> = entries.iter().map(|entry| entry.id.clone()).collect();
        div()
            .child(dialog::title(title, WIDTH))
            .when(count > 1, |body| body.child(title_list(&names).mt(px(12.0))))
            .child(dialog::warning(
                i18n::tr("libraryDelete:diskWarning"),
                takes_children.then(|| i18n::tr("libraryDelete:seriesNote").into()),
            ))
            .child(
                buttons()
                    .child(
                        Button::new("library.delete.cancel", i18n::tr("libraryDelete:cancel"))
                            .variant(ButtonVariant::Soft)
                            .on_click(
                                cx.listener(|dialog, _, _, cx| dialog.act(cx, |page, cx| page.close_confirmation(cx))),
                            ),
                    )
                    .child(
                        Button::new("library.delete.confirm", t!("libraryDelete:confirm", count = count))
                            .variant(ButtonVariant::Danger)
                            .disabled(count == 0)
                            .on_click(cx.listener(move |dialog, _, _, cx| {
                                let ids = ids.clone();
                                dialog.act(cx, move |page, cx| page.run_deletion(ids, cx));
                            })),
                    ),
            )
    }

    fn progress(&self, (total, processed, stopping): (usize, usize, bool), cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let fraction = if total == 0 {
            0.0
        } else {
            processed as f32 / total as f32
        };
        div()
            .child(dialog::title(i18n::tr("libraryDelete:progressTitle"), WIDTH))
            .child(
                div()
                    .mt(px(20.0))
                    .h(px(8.0))
                    .w_full()
                    .rounded(theme::RADIUS_PILL)
                    .bg(p.gauge_track)
                    .child(
                        div()
                            .h_full()
                            .w(gpui::relative(fraction.clamp(0.0, 1.0)))
                            .rounded(theme::RADIUS_PILL)
                            .bg(theme::gauge_gradient()),
                    ),
            )
            .child(
                div()
                    .mt(px(8.0))
                    .text_size(px(14.0))
                    .text_color(p.text_secondary)
                    .child(t!("libraryDelete:progress", done = processed, total = total)),
            )
            .child(
                div()
                    .mt(px(4.0))
                    .text_size(px(12.0))
                    .text_color(p.text_tertiary)
                    .child(i18n::tr("libraryDelete:progressHint")),
            )
            .child(
                buttons().child(
                    Button::new(
                        "library.delete.stop",
                        i18n::tr(if stopping {
                            "libraryDelete:stopping"
                        } else {
                            "libraryDelete:stop"
                        }),
                    )
                    .variant(ButtonVariant::Soft)
                    .disabled(stopping)
                    .on_click(cx.listener(|dialog, _, _, cx| dialog.act(cx, |page, cx| page.stop_deletion(cx)))),
                ),
            )
    }
}

pub(super) fn buttons() -> Div {
    dialog::foot()
}

impl<V: DeletionHost> Render for DeleteDialog<V> {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (frozen, run) = {
            let page = self.page.read(cx);
            (page.frozen().to_vec(), page.run_view().cloned())
        };
        let body = match run {
            Some(RunView::Running {
                total,
                processed,
                stopping,
            }) => self.progress((total, processed, stopping), cx),
            Some(RunView::Done(summary)) => self.summary(&frozen, &summary, cx),
            None => self.confirm(&frozen, cx),
        };
        div()
            .id(SharedString::from("library.delete.dialog"))
            .p(dialog::PAD)
            .child(body)
    }
}

#[cfg(test)]
mod tests {
    use super::preview;

    #[test]
    fn six_names_beat_five_and_one_more() {
        let names: Vec<u8> = (0..6).collect();
        assert_eq!(preview(&names), (names.clone(), 0));
        let names: Vec<u8> = (0..9).collect();
        assert_eq!(preview(&names), (vec![0, 1, 2, 3, 4], 4));
    }
}
