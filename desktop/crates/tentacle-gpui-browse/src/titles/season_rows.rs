//! LES LIGNES de la feuille des saisons (`SeasonRows.tsx`) : une saison qui se demande se COCHE —
//! la ligne entière pour cible ; une saison qui ne se demande pas dit où elle en est, d'un glyphe
//! ET d'un mot (« Dans la bibliothèque », « Demandée »), jamais de la couleur seule.
use gpui::{AnyElement, Context, SharedString, div, prelude::*, px};
use tentacle_client::{SeasonPickLabel, SeasonPickRow, SeasonPickStatus, SeasonPickTone};
use tentacle_gpui_kit::theme::{self, TextScaleExt};
use tentacle_gpui_kit::{Icon, bench, i18n, icon};

use super::seasons::SeasonSheet;

fn label_of(label: &SeasonPickLabel) -> String {
    match label {
        SeasonPickLabel::Name { text } => text.clone(),
        SeasonPickLabel::Number { number } => {
            i18n::tr_with("requests:seasonFallback", &[("number", number.to_string())])
        }
        SeasonPickLabel::Group { count, parts } => {
            // « 1–4, 6 et 8 » : les morceaux joints dans la langue.
            let list = match parts.split_last() {
                Some((last, rest)) if !rest.is_empty() => {
                    format!("{} {} {last}", rest.join(", "), i18n::tr("requests:and"))
                }
                _ => parts.concat(),
            };
            i18n::tr_with("requests:seasons", &[("count", count.to_string()), ("list", list)])
        }
    }
}

impl SeasonSheet {
    /// Une saison qui ne se demande pas : son nom, puis où elle en est (glyphe et mot).
    pub(super) fn settled_row(row: &SeasonPickRow, status: &SeasonPickStatus) -> AnyElement {
        let p = theme::palette();
        let (label, tone) = match status {
            SeasonPickStatus::InLibrary => (i18n::tr("requests:seasonInLibrary"), SeasonPickTone::Ready),
            SeasonPickStatus::Stated { label, tone } => (label.clone(), *tone),
        };
        let (glyph, ink, plate) = match tone {
            SeasonPickTone::Ready => (Icon::CheckBold, p.status_success_fg, p.status_success_bg),
            SeasonPickTone::Pending => (Icon::Clock, p.status_info_fg, p.status_info_bg),
            SeasonPickTone::Neutral => (Icon::LockBold, p.text_secondary, p.fill_medium),
        };
        let chip = (!label.is_empty()).then(|| {
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(px(4.0))
                .h(px(24.0))
                .px(px(8.0))
                .rounded(theme::RADIUS_PILL)
                .bg(plate)
                .text_scale(theme::TEXT_XS)
                .font_weight(theme::WEIGHT_MEDIUM)
                .text_color(ink)
                .child(icon(glyph, px(12.0), ink))
                .child(label)
        });
        div()
            .min_h(px(48.0))
            .px(px(12.0))
            .flex()
            .items_center()
            .gap(px(12.0))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_scale(theme::TEXT_SM)
                    .text_color(p.text_tertiary)
                    .child(label_of(&row.label)),
            )
            .children(chip)
            .into_any_element()
    }

    /// Une saison qui se COCHE : la ligne entière pour cible, la case du socle (cochée : l'aplat d'accent).
    pub(super) fn check_row(row: &SeasonPickRow, cx: &mut Context<Self>) -> AnyElement {
        let p = theme::palette();
        let number = row.number;
        let id = SharedString::from(format!("seasons.row.{number}"));
        let detail = row
            .episodes
            .map(|count| i18n::tr_with("requests:seasonEpisodes", &[("count", (count as i64).to_string())]));
        let check = div()
            .size(px(20.0))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .rounded(theme::RADIUS_SM)
            .when(row.selected, |check| {
                check.bg(p.accent).child(icon(Icon::CheckBold, px(14.0), p.on_accent))
            })
            .when(!row.selected, |check| check.border_1().border_color(p.text_tertiary));
        div()
            .id(id.clone())
            .children(bench::probe(id))
            .relative()
            .min_h(px(48.0))
            .px(px(12.0))
            .flex()
            .items_center()
            .gap(px(12.0))
            .rounded(theme::RADIUS_MD)
            .cursor_pointer()
            .hover(|line| line.bg(theme::palette().fill_soft))
            .on_click(cx.listener(move |sheet, _, _, cx| sheet.toggle(number, cx)))
            .child(check)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_scale(theme::TEXT_SM)
                    .font_weight(theme::WEIGHT_MEDIUM)
                    .text_color(p.text_primary)
                    .child(label_of(&row.label)),
            )
            .children(detail.map(|detail| {
                div()
                    .flex_none()
                    .text_scale(theme::TEXT_XS)
                    .text_color(p.text_tertiary)
                    .child(detail)
            }))
            .into_any_element()
    }
}
