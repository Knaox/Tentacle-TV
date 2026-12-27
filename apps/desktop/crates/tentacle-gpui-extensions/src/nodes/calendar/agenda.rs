//! LE FIL DES JOURS : un jour par bande — son numéro en géant à gauche, ce qui sort à droite, sur autant de colonnes
//! que la page en tient. Chaque jour est aux couleurs de sa première sortie.
use gpui::{AnyElement, Context, Div, Window, div, prelude::*, px};
use tentacle_client::{ViewCalendarEvent, WhenStyle};
use tentacle_gpui_kit::components::{TitleSize, title};
use tentacle_gpui_kit::theme::{self, Scope, WEIGHT_650, WEIGHT_MEDIUM};
use tentacle_gpui_kit::{bench, i18n, t};

use super::Days;
use crate::pane::Pane;
use tentacle_client::view_days::{day_label, parse, weekday, weekday_long};

/// La marge des jours, à gauche.
const MARGIN: f32 = 168.0;
const COLUMN: f32 = 300.0;
const GAP: f32 = 8.0;
const THUMB: f32 = 90.0;

impl Pane {
    pub(super) fn agenda_board(
        &mut self,
        key: &str,
        days: &Days<'_>,
        today: Option<&str>,
        width: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let places = self.ui.rows.clone();
        let mut board = div().w_full().flex().flex_col();
        for (date, events) in days {
            let scope = format!("{key}/line-{date}");
            // Un jour loin de l'écran n'est qu'une cale de sa hauteur.
            let far = places.far_height(&scope, window);
            let line = match far {
                Some(height) => div().w_full().h(px(height)).into_any_element(),
                None => {
                    let film = events
                        .iter()
                        .find_map(|event| event.image.as_ref())
                        .and_then(|image| self.skin_of(image, cx));
                    match film {
                        Some(skin) => theme::scoped(Scope::Film(skin), || {
                            self.agenda_day(key, date, events, today, width, cx)
                        })
                        .into_any_element(),
                        None => self.agenda_day(key, date, events, today, width, cx).into_any_element(),
                    }
                }
            };
            board = board.child(
                div()
                    .relative()
                    .w_full()
                    .child(line)
                    .child(places.probe(scope, far.is_some(), window))
                    .when(today == Some(*date), |line| line.child(self.today_probe(date, cx))),
            );
        }
        board.into_any_element()
    }

    fn agenda_day(
        &mut self,
        key: &str,
        date: &str,
        events: &[&ViewCalendarEvent],
        today: Option<&str>,
        width: f32,
        cx: &mut Context<Self>,
    ) -> Div {
        let p = theme::palette();
        let lang = i18n::current_lang().code();
        let is_today = today == Some(date);
        let past = today.is_some_and(|today| date < today);
        let (number, name, month) = match (parse(date), weekday(date)) {
            (Some((_, _, day)), Some(at)) => {
                let style = WhenStyle::DayMonth;
                let whole = tentacle_client::format_day_text(date, lang, style).unwrap_or_default();
                let month = whole.replace(char::is_numeric, "").trim().to_owned();
                (day.to_string(), weekday_long(at, lang).to_owned(), month)
            }
            _ => (String::new(), day_label(date, lang), String::new()),
        };
        let margin = div()
            .flex_none()
            .w(px(MARGIN))
            .flex()
            .flex_col()
            .child(
                title(number, TitleSize::D1)
                    .points(px(76.0))
                    .color(match (is_today, past) {
                        (true, _) => p.accent,
                        (_, true) => p.text_tertiary,
                        _ => p.text_primary,
                    }),
            )
            .child(
                div()
                    .mt(px(8.0))
                    .text_size(px(15.0))
                    .line_height(px(20.0))
                    .font_weight(WEIGHT_650)
                    .text_color(if is_today { p.accent } else { p.text_primary })
                    .child(if is_today { t!("extensionViews:today") } else { name }),
            )
            .child(
                div()
                    .text_size(px(14.0))
                    .line_height(px(20.0))
                    .font_weight(WEIGHT_MEDIUM)
                    .text_color(p.text_tertiary)
                    .child(month),
            );
        let room = width - MARGIN;
        let count = ((room + GAP) / (COLUMN + GAP)).floor().max(1.0);
        let column = ((room - GAP * (count - 1.0)) / count).floor();
        let mut list = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_wrap()
            .items_start()
            .gap(px(GAP))
            .when(past, |list| list.opacity(0.6));
        if events.is_empty() {
            list = list.child(
                div()
                    .h(px(70.0))
                    .flex()
                    .items_center()
                    .text_size(px(15.0))
                    .text_color(p.text_tertiary)
                    .child(t!("extensionViews:noEvents")),
            );
        }
        for event in events {
            list = list.child(self.event_row(key, event, column, THUMB, cx));
        }
        div()
            .w_full()
            .py(px(26.0))
            .flex()
            .items_start()
            .border_t_1()
            .border_color(if is_today { p.accent } else { p.border_subtle })
            .children(bench::probe(format!("ext.day.{date}")))
            .child(margin)
            .child(list)
    }
}
