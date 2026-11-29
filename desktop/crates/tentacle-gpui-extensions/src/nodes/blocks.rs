//! Les blocs de CHIFFRES et de FAITS : tuiles (`stats`), lignes libellé-valeur (`facts`), étapes
//! (`steps`).
use gpui::{Context, Div, Window, div, prelude::*, px};
use tentacle_client::{ViewFact, ViewStat, ViewStep, ViewStepState, ViewTone};
use tentacle_gpui_kit::theme::{self, FONT_DISPLAY, WEIGHT_BOLD, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, icon};

use crate::look;
use crate::pane::Pane;
use crate::parts::paragraphs;

/// Des tuiles de chiffres : la valeur en grand (à son ton), le libellé, la précision.
pub(super) fn stats(items: &[ViewStat]) -> Div {
    let p = theme::palette();
    let mut row = div().w_full().flex().flex_wrap().gap(px(12.0));
    for item in items {
        let mut tile = div()
            .flex_1()
            .min_w(px(160.0))
            .p(px(16.0))
            .flex()
            .flex_col()
            .gap(px(4.0))
            .rounded(theme::RADIUS_LG)
            .bg(p.surface_2)
            .child(
                div()
                    .text_size(px(12.0))
                    .font_weight(WEIGHT_MEDIUM)
                    .text_color(p.text_tertiary)
                    .child(item.label.clone()),
            )
            .child(
                div()
                    .font_family(FONT_DISPLAY)
                    .text_size(px(28.0))
                    .line_height(px(34.0))
                    .font_weight(WEIGHT_BOLD)
                    .text_color(look::tone_text(item.tone, p.text_primary))
                    .child(item.value.clone()),
            );
        if let Some(hint) = &item.hint {
            tile = tile.child(
                div()
                    .text_size(px(12.0))
                    .text_color(p.text_tertiary)
                    .child(hint.clone()),
            );
        }
        row = row.child(tile);
    }
    row
}

/// Des faits : le libellé à gauche, la valeur à droite (à son ton), un filet entre deux lignes.
pub(super) fn facts(rows: &[ViewFact]) -> Div {
    let p = theme::palette();
    let mut list = div().w_full().max_w(px(640.0)).flex().flex_col();
    for (index, row) in rows.iter().enumerate() {
        list = list.child(
            div()
                .w_full()
                .py(px(9.0))
                .flex()
                .items_start()
                .justify_between()
                .gap(px(24.0))
                .when(index > 0, |line| line.border_t_1().border_color(p.border_subtle))
                .text_size(px(14.0))
                .line_height(px(20.0))
                .child(
                    div()
                        .flex_none()
                        .max_w(px(260.0))
                        .text_color(p.text_tertiary)
                        .child(row.label.clone()),
                )
                .child(
                    div()
                        .min_w_0()
                        .text_color(look::tone_text(row.tone, p.text_primary))
                        .font_weight(if row.tone == ViewTone::Neutral {
                            WEIGHT_MEDIUM
                        } else {
                            WEIGHT_SEMIBOLD
                        })
                        .child(row.value.clone()),
                ),
        );
    }
    list
}

impl Pane {
    /// Des étapes : la pastille de l'état (faite, en cours, à venir, en erreur), le trait qui les
    /// relie, le titre, la phrase, puis ce que l'étape porte (une adresse à copier…).
    pub(super) fn steps_node(
        &mut self,
        key: &str,
        items: &[ViewStep],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let p = theme::palette();
        let mut column = div().w_full().max_w(px(720.0)).flex().flex_col();
        let last = items.len().saturating_sub(1);
        for (index, step) in items.iter().enumerate() {
            let (fill, mark) = match step.state {
                ViewStepState::Done => (p.status_success, Some(icon(Icon::CheckBold, px(12.0), p.surface_0))),
                ViewStepState::Current => (p.accent, None),
                ViewStepState::Error => (p.status_error, Some(icon(Icon::XBold, px(12.0), p.surface_0))),
                ViewStepState::Todo => (p.fill_strong, None),
            };
            let bullet = div()
                .flex_none()
                .size(px(22.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_PILL)
                .bg(fill)
                .text_size(px(11.0))
                .font_weight(WEIGHT_BOLD)
                .text_color(if step.state == ViewStepState::Todo {
                    p.text_secondary
                } else {
                    p.on_accent
                })
                .map(|bullet| match mark {
                    Some(mark) => bullet.child(mark),
                    None => bullet.child((index + 1).to_string()),
                });
            let rail = div()
                .flex_none()
                .w(px(22.0))
                .flex()
                .flex_col()
                .items_center()
                .child(bullet)
                .when(index < last, |rail| {
                    rail.child(
                        div()
                            .flex_1()
                            .w(px(2.0))
                            .min_h(px(12.0))
                            .my(px(4.0))
                            .bg(p.border_subtle),
                    )
                });
            let mut words = div()
                .min_w_0()
                .flex_1()
                .pb(px(18.0))
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(
                    div()
                        .text_size(px(15.0))
                        .line_height(px(22.0))
                        .font_weight(WEIGHT_SEMIBOLD)
                        .text_color(if step.state == ViewStepState::Todo {
                            p.text_secondary
                        } else {
                            p.text_primary
                        })
                        .child(step.title.clone()),
                );
            if let Some(text) = &step.text {
                words = words.child(
                    div()
                        .text_size(px(13.0))
                        .line_height(px(19.0))
                        .text_color(p.text_tertiary)
                        .child(paragraphs(text, 4.0, None)),
                );
            }
            let children = self.nodes(&step.children, &format!("{key}.s{index}"), window, cx);
            if !children.is_empty() {
                words = words.child(div().mt(px(4.0)).flex().flex_col().gap(px(10.0)).children(children));
            }
            column = column.child(div().w_full().flex().gap(px(12.0)).child(rail).child(words));
        }
        column
    }
}
