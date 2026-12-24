//! Les blocs de CHIFFRES et de FAITS : tuiles (`stats`), lignes libellé-valeur (`facts`). Les étapes
//! (`steps`) : `steps.rs`.
use gpui::{Div, div, prelude::*, px};
use tentacle_client::{ViewFact, ViewStat, ViewTone};
use tentacle_gpui_kit::components::{TitleSize, title};
use tentacle_gpui_kit::theme::{self, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};

use crate::look;

/// Des chiffres, en géant (la valeur à son ton), leur libellé dessous, la précision à côté.
pub(super) fn stats(items: &[ViewStat]) -> Div {
    let p = theme::palette();
    div()
        .w_full()
        .flex()
        .flex_wrap()
        .gap_x(px(44.0))
        .gap_y(px(26.0))
        .children(items.iter().map(|item| {
            div()
                .min_w(px(120.0))
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(
                    title(item.value.clone(), TitleSize::D2)
                        .points(px(54.0))
                        .max_width(px(420.0))
                        .color(look::tone_text(item.tone, p.text_primary)),
                )
                .child(
                    div()
                        .text_size(px(15.0))
                        .line_height(px(20.0))
                        .font_weight(WEIGHT_SEMIBOLD)
                        .text_color(p.text_secondary)
                        .child(item.label.clone()),
                )
                .children(item.hint.clone().map(|hint| {
                    div()
                        .max_w(px(260.0))
                        .text_size(px(13.0))
                        .line_height(px(18.0))
                        .text_color(p.text_tertiary)
                        .child(hint)
                }))
        }))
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

/// Des faits dans une CARTE (`section` à l'habit `card`, les informations de la fiche d'un titre) : une grille qui
/// remplit la carte — le surtitre du fait, sa valeur dessous —, comme « Informations » de la fiche du cœur
/// (`DetailFacts`) ; plus une liste plafonnée à 640 qui laissait la moitié de la carte vide (M-16).
pub(super) fn facts_grid(rows: &[ViewFact]) -> Div {
    let p = theme::palette();
    div()
        .w_full()
        .flex()
        .flex_wrap()
        .gap_x(px(32.0))
        .gap_y(px(18.0))
        .children(rows.iter().map(|row| {
            div()
                .flex_grow(1.0)
                .flex_basis(px(200.0))
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(
                    div()
                        .text_size(px(12.0))
                        .line_height(px(16.0))
                        .font_weight(WEIGHT_SEMIBOLD)
                        .text_color(p.text_tertiary)
                        .child(row.label.clone()),
                )
                .child(
                    div()
                        .text_size(px(14.0))
                        .line_height(px(20.0))
                        .text_color(look::tone_text(row.tone, p.text_primary))
                        .child(row.value.clone()),
                )
        }))
}

/// Des faits dans la colonne de CÔTÉ d'une fiche (`DetailInfo` de la référence) : le libellé dans une colonne
/// de 104, la valeur alignée à GAUCHE à côté, sans filets, 12 entre deux.
pub(super) fn facts_compact(rows: &[ViewFact]) -> Div {
    let p = theme::palette();
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .children(rows.iter().map(|row| {
            div()
                .w_full()
                .flex()
                .items_start()
                .gap(px(12.0))
                .text_size(px(14.0))
                .line_height(px(20.0))
                .child(
                    div()
                        .flex_none()
                        .w(px(104.0))
                        .text_color(p.text_tertiary)
                        .child(row.label.clone()),
                )
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .text_color(look::tone_text(row.tone, p.text_primary))
                        .child(row.value.clone()),
                )
        }))
}
