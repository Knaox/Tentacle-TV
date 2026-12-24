//! LA BARRE du mode sélection — `DeletionSelectionBar` : une capsule d'encre pleine qui flotte au
//! bas de la fenêtre (celle de Ma liste et de Mes favoris), sans flou. Combien, sur combien, puis
//! « Tout sélectionner (N) » (la bibliothèque filtrée ENTIÈRE), « Tout désélectionner » ; à part,
//! « Supprimer… » — la seule action en couleur, en rouge, qui n'agit pas : elle ouvre la confirmation —
//! et « Terminer ».
use gpui::{Context, Div, div, prelude::*, px};
use tentacle_client::DeletionGesture;
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, tip};
use tentacle_gpui_kit::glass::{self, GlassSpec};
use tentacle_gpui_kit::paint::frost::Grade;
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, i18n, t};

use super::{DeletionHost, DeletionOps, DeletionRun};

/// Ce que dit la seconde ligne : l'échec du relevé, la préparation, rien à supprimer, ou Échap.
fn status_line<V: DeletionHost>(page: &V) -> (String, bool) {
    let deletion = page.deletion();
    if deletion.failed {
        (i18n::tr("libraryDelete:preparingFailed"), true)
    } else if deletion.entries.is_none() {
        (i18n::tr("libraryDelete:preparing"), false)
    } else if deletion.selectable_count() == 0 {
        (i18n::tr("libraryDelete:nothingDeletable"), false)
    } else {
        (
            page.deletion_note()
                .unwrap_or_else(|| i18n::tr("libraryDelete:escapeHint")),
            false,
        )
    }
}

pub fn selection_bar<V: DeletionHost>(page: &V, cx: &mut Context<V>) -> Div {
    let p = theme::palette();
    let deletion = page.deletion();
    let count = deletion.selected.len();
    let selectable = deletion.selectable_count();
    let ready = deletion.entries.is_some();
    let headline = if count == 0 {
        i18n::tr("libraryDelete:selectedNone")
    } else {
        t!("libraryDelete:selectedCount", count = count)
    };
    let (line, error) = status_line(page);
    let status = div()
        .min_w_0()
        .flex_1()
        .child(
            div()
                .flex()
                .gap(px(6.0))
                .text_size(px(14.0))
                .font_weight(WEIGHT_SEMIBOLD)
                .text_color(p.text_primary)
                .child(headline)
                .when(ready, |row| {
                    row.child(
                        div()
                            .font_weight(theme::WEIGHT_NORMAL)
                            .text_color(p.text_tertiary)
                            .child(t!("libraryDelete:ofTotal", count = deletion.order.len())),
                    )
                }),
        )
        .child(
            div()
                .mt(px(2.0))
                .truncate()
                .text_size(px(12.0))
                .text_color(if error { p.status_error_fg } else { p.text_tertiary })
                .child(line),
        );
    let choose = if deletion.failed {
        Button::new("library.delete.retry", i18n::tr("libraryDelete:retry"))
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Small)
            .on_click(cx.listener(|page, _, _, cx| page.index_deletable(cx)))
    } else {
        Button::new("library.delete.all", t!("libraryDelete:selectAll", count = selectable))
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Small)
            .disabled(!ready || selectable == 0 || count == selectable)
            .on_click(cx.listener(|page, _, _, cx| page.select(DeletionGesture::All, cx)))
    };
    let actions = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(4.0))
        .child(choose)
        .child(
            Button::new("library.delete.none", i18n::tr("libraryDelete:deselectAll"))
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Small)
                .disabled(count == 0)
                .on_click(cx.listener(|page, _, _, cx| page.select(DeletionGesture::Clear, cx))),
        )
        .child(div().mx(px(6.0)).w(px(1.0)).h(px(24.0)).bg(p.border_subtle))
        .child(
            Button::new("library.delete.open", i18n::tr("libraryDelete:delete"))
                .variant(ButtonVariant::Danger)
                .size(ButtonSize::Small)
                .icon(Icon::Trash)
                .disabled(count == 0)
                .on_click(cx.listener(|page, _, window, cx| page.open_confirmation(window, cx))),
        )
        .child(
            div()
                .child(
                    Button::new("library.delete.done", i18n::tr("libraryDelete:done"))
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Small)
                        .icon(Icon::X)
                        .on_click(cx.listener(|page, _, _, cx| page.exit_deletion(cx))),
                )
                .id("library.delete.done.tip")
                .tooltip(tip(i18n::tr("libraryDelete:escapeHint"))),
        );
    div()
        .absolute()
        .left_0()
        .right_0()
        .bottom(px(24.0))
        .px(px(16.0))
        .flex()
        .justify_center()
        .child(
            glass::surface("library.delete.bar", GlassSpec::surface().radius(24.0))
                .occlude()
                .w_full()
                .max_w(px(896.0))
                .flex()
                .flex_wrap()
                .items_center()
                .gap_x(px(16.0))
                .gap_y(px(8.0))
                .py(px(10.0))
                .pl(px(20.0))
                .pr(px(10.0))
                .plate(px(24.0), Grade::Deep)
                .shadow(theme::shadow_dropdown())
                .child(status)
                .child(actions),
        )
}

/// La pastille « Sélectionner » / « Terminer » (`chipCls`) d'un hôte qui la pose lui-même ; rien sans
/// le droit.
pub fn select_chip<V: DeletionHost>(page: &V, name: &'static str, cx: &mut Context<V>) -> Option<gpui::AnyElement> {
    if !page.deletion().allowed() {
        return None;
    }
    let active = page.deletion().active;
    let ink = crate::library::bar::toolbar::chip_ink(active);
    let chip = crate::library::bar::toolbar::chip(name, active)
        .child(tentacle_gpui_kit::icon(Icon::CheckSquare, px(17.0), ink))
        .child(i18n::tr(if active {
            "libraryDelete:done"
        } else {
            "libraryDelete:select"
        }))
        .tooltip(tip(i18n::tr("libraryDelete:selectHint")))
        .on_click(cx.listener(|page, _, _, cx| {
            if page.deletion().active {
                page.exit_deletion(cx);
            } else {
                page.enter_deletion(cx);
            }
        }));
    Some(chip.into_any_element())
}
