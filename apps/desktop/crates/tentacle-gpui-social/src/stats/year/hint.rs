//! L'INFOBULLE d'une colonne : le jour ou le mois, le temps, ce qui en est mesuré, et les titres qu'on y a
//! vus pour la dernière fois. Elle ne dit jamais « surtout X » : le serveur ne le dit pas.
use gpui::{Div, ParentElement, Styled, div, prelude::FluentBuilder, px};
use tentacle_gpui_kit::{t, theme};

use super::super::words::{day, duration};
use super::{HEIGHT, YearChart, paint};
use tentacle_client::frieze::Unit;

const WIDTH: f32 = 268.0;
/// Les titres nommés ; au-delà, leur nombre.
const NAMED: usize = 5;

impl YearChart {
    pub(super) fn hint(&self, rank: usize, tallest: f64, width: f32) -> Div {
        let p = theme::palette();
        let column = &self.frieze.columns[rank];
        let seconds = column.seconds();
        let when = match self.frieze.unit {
            Unit::Year => column.key.clone(),
            _ => day(&column.key, true),
        };
        let time = if seconds > 0.0 {
            duration(seconds)
        } else {
            t!("stats:noViewing")
        };
        let mut titles = div().flex().flex_col().gap(px(5.0));
        for band in column.bands.iter().take(NAMED) {
            let title = &self.frieze.titles[band.title];
            titles = titles.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .size(px(9.0))
                            .flex_none()
                            .rounded(px(3.0))
                            .bg(self.color(band.title, true)),
                    )
                    .child(div().min_w_0().truncate().child(title.name.clone())),
            );
        }
        let more = column.bands.len().saturating_sub(NAMED);
        let split = column.measured > 0.0 && column.estimated > 0.0;
        let small = || {
            div()
                .text_size(px(12.5))
                .line_height(px(17.0))
                .text_color(p.text_tertiary)
        };
        // Contre la colonne, au-dessus d'elle si elle est basse, jamais hors de la frise.
        let (left, wide) = paint::span(rank, self.frieze.columns.len(), width);
        let left = (left + wide / 2.0 - WIDTH / 2.0).clamp(0.0, (width - WIDTH).max(0.0));
        let share = if tallest > 0.0 { (seconds / tallest) as f32 } else { 0.0 };
        let bottom = (HEIGHT * share + 12.0).min(HEIGHT - 40.0);
        div()
            .absolute()
            .left(px(left))
            .bottom(px(bottom))
            .w(px(WIDTH))
            .p(px(14.0))
            .rounded(px(16.0))
            .bg(p.surface_4)
            .shadow(theme::shadow_dropdown())
            .text_size(px(14.0))
            .line_height(px(19.0))
            .text_color(p.text_primary)
            .child(small().child(when))
            .child(
                div()
                    .text_size(px(20.0))
                    .line_height(px(25.0))
                    .font_weight(theme::WEIGHT_BOLD)
                    .child(time),
            )
            .when(split, |hint| {
                hint.child(small().child(format!(
                    "{} : {}",
                    t!("stats:legendMeasured"),
                    duration(column.measured)
                )))
            })
            .when(!column.bands.is_empty(), |hint| {
                hint.child(small().mt(px(8.0)).mb(px(5.0)).child(t!("stats:friezeSeen")))
                    .child(titles)
            })
            .when(more > 0, |hint| {
                hint.child(small().mt(px(5.0)).child(t!("stats:friezeMore", count = more)))
            })
    }
}
