//! LE MOIS : un mur d'affiches, une case par jour. Un jour à plusieurs sorties s'ouvre sous sa semaine.
use std::collections::HashMap;

use gpui::{AnyElement, Context, Window, div, prelude::*, px};
use tentacle_client::ViewCalendarEvent;
use tentacle_gpui_kit::i18n;
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};

use super::Days;
use crate::pane::Pane;
use tentacle_client::view_days::{MonthDay, weekday_short};

const GAP: f32 = 8.0;
/// Les proportions d'une case : un peu plus haute que large, l'affiche y tient sans se couper trop.
const TALL: f32 = 1.24;

impl Pane {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn month_board(
        &mut self,
        key: &str,
        weeks: &[Vec<MonthDay>],
        days: &Days<'_>,
        today: Option<&str>,
        width: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = theme::palette();
        let lang = i18n::current_lang().code();
        // La gouttière entre deux cases : le reste se partage au demi-point.
        let cell = (((width - GAP * 6.0) / 7.0) * 2.0).floor() / 2.0;
        let height = (cell * TALL).round();
        let by_date: HashMap<&str, &[&ViewCalendarEvent]> =
            days.iter().map(|(date, list)| (*date, list.as_slice())).collect();
        let names = div().flex().gap(px(GAP)).children((0..7).map(|at| {
            div()
                .w(px(cell))
                .pl(px(4.0))
                .text_size(px(13.0))
                .line_height(px(18.0))
                .font_weight(WEIGHT_SEMIBOLD)
                .text_color(p.text_tertiary)
                .child(weekday_short(at, lang))
        }));
        let open = self.ui.open_day.clone();
        let places = self.ui.rows.clone();
        let mut board = div().w_full().flex().flex_col().gap(px(GAP)).child(names);
        for week in weeks {
            let scope = format!("{key}/week-{}", week[0].date);
            // Une semaine loin de l'écran n'est qu'une cale de sa hauteur.
            let far = places.far_height(&scope, window);
            let row = match far {
                Some(height) => div().w_full().h(px(height)),
                None => div().w_full().flex().gap(px(GAP)).children(week.iter().map(|day| {
                    let events = by_date.get(day.date.as_str()).copied().unwrap_or_default();
                    self.month_cell(key, day, events, today, (cell, height), cx)
                })),
            };
            board = board.child(row.relative().child(places.probe(scope, far.is_some(), window)));
            let shown = open
                .as_deref()
                .filter(|open| week.iter().any(|day| day.date == *open))
                .and_then(|open| Some((open, by_date.get(open).copied()?)));
            if let Some((date, events)) = shown {
                board = board.child(self.open_day(key, date, events, width, cx));
            }
        }
        board.into_any_element()
    }
}
