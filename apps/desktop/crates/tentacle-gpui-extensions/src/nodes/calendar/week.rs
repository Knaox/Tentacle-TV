//! LA SEMAINE : sept colonnes. La première sortie d'un jour a son affiche ; les autres se serrent dessous, et une
//! journée très chargée se replie derrière « +N » — elle reste lisible à vingt sorties.
use std::collections::HashMap;

use gpui::{AnyElement, Context, Div, div, prelude::*, px};
use tentacle_client::ViewCalendarEvent;
use tentacle_gpui_kit::components::{TitleSize, title};
use tentacle_gpui_kit::theme::{self, Scope, WEIGHT_650, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{bench, i18n, t};

use super::Days;
use crate::look;
use crate::pane::Pane;
use tentacle_client::view_days::{parse, week_days, weekday, weekday_short};

const GAP: f32 = 12.0;
/// Les sorties montrées d'un jour avant de le déplier.
const SHOWN: usize = 6;
const THUMB: f32 = 57.0;
/// Les sorties d'un jour montrées avec leur image de fond.
const WIDE: usize = 3;
/// Une colonne plus étroite garde le nom du jour : « Aujourd'hui » y couperait la date.
const NAMED: f32 = 130.0;

impl Pane {
    pub(super) fn week_board(
        &mut self,
        key: &str,
        period: &str,
        days: &Days<'_>,
        today: Option<&str>,
        width: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let by_date: HashMap<&str, &[&ViewCalendarEvent]> =
            days.iter().map(|(date, list)| (*date, list.as_slice())).collect();
        // La semaine entière, jours vides compris ; une période que l'app ne sait pas situer : les jours servis.
        let first = days.first().map_or("", |day| day.0);
        let dates = week_days(period)
            .or_else(|| week_days(first))
            .unwrap_or_else(|| days.iter().map(|day| day.0.to_owned()).collect());
        let count = dates.len().max(1) as f32;
        let column = ((width - GAP * (count - 1.0)) / count).floor();
        div()
            .w_full()
            .flex()
            .items_start()
            .gap(px(GAP))
            .children(dates.iter().map(|date| {
                let events = by_date.get(date.as_str()).copied().unwrap_or_default();
                let film = events
                    .iter()
                    .find_map(|event| event.image.as_ref())
                    .and_then(|image| self.skin_of(image, cx));
                match film {
                    Some(skin) => theme::scoped(Scope::Film(skin), || {
                        self.week_day(key, date, events, today, column, cx)
                    })
                    .into_any_element(),
                    None => self.week_day(key, date, events, today, column, cx).into_any_element(),
                }
            }))
            .into_any_element()
    }

    fn week_day(
        &mut self,
        key: &str,
        date: &str,
        events: &[&ViewCalendarEvent],
        today: Option<&str>,
        width: f32,
        cx: &mut Context<Self>,
    ) -> Div {
        let p = theme::palette();
        let is_today = today == Some(date);
        let past = today.is_some_and(|today| date < today);
        let name = weekday(date).map_or("", |at| weekday_short(at, i18n::current_lang().code()));
        let number = parse(date).map_or_else(|| date.to_owned(), |(_, _, day)| day.to_string());
        let head = div()
            .w_full()
            .pb(px(10.0))
            .flex()
            .items_end()
            .gap(px(8.0))
            .border_b(px(3.0))
            .border_color(match (is_today, events.is_empty()) {
                (true, _) => p.accent,
                (false, true) => p.border_subtle,
                (false, false) => gpui::Rgba { a: 0.45, ..p.accent },
            })
            .child(title(number, TitleSize::D2).points(px(42.0)).color(if past {
                p.text_tertiary
            } else {
                p.text_primary
            }))
            .child(
                div()
                    .min_w_0()
                    .pb(px(3.0))
                    .truncate()
                    .text_size(px(13.0))
                    .font_weight(if is_today { WEIGHT_650 } else { WEIGHT_SEMIBOLD })
                    .text_color(if is_today { p.accent } else { p.text_tertiary })
                    .child(if is_today && width >= NAMED {
                        t!("extensionViews:today")
                    } else {
                        name.to_owned()
                    }),
            );
        let mut column = div()
            .flex_none()
            .w(px(width))
            .flex()
            .flex_col()
            .gap(px(6.0))
            .children(bench::probe(format!("ext.day.{date}")))
            .child(head);
        if events.is_empty() {
            return column.child(
                div()
                    .pt(px(8.0))
                    .text_size(px(13.0))
                    .text_color(p.text_disabled)
                    .child(t!("extensionViews:noEvents")),
            );
        }
        let scope = format!("{key}/{date}");
        let open = self.ui.expanded.contains(&scope);
        let shown = if open || events.len() <= SHOWN + 1 {
            events.len()
        } else {
            SHOWN
        };
        for (index, event) in events.iter().take(shown).enumerate() {
            // La première sortie a son affiche ; les trois premières, leur image de fond quand l'extension la donne.
            let pictured = index == 0 || (index < WIDE && event.backdrop.is_some());
            column = column.child(if pictured {
                div()
                    .pt(px(8.0))
                    .pb(px(6.0))
                    .child(self.event_poster(&scope, event, width, (past, true), cx))
                    .into_any_element()
            } else {
                self.event_row(&scope, event, width, THUMB, cx)
            });
        }
        let hidden = events.len() - shown;
        if hidden == 0 && !open {
            return column;
        }
        let toggle = scope.clone();
        column.child(
            div()
                .id(look::id(&scope, "all"))
                .h(px(34.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_PILL)
                .bg(p.fill_subtle)
                .text_size(px(13.0))
                .font_weight(WEIGHT_SEMIBOLD)
                .text_color(p.text_secondary)
                .cursor_pointer()
                .hover(move |style| style.bg(p.fill_soft).text_color(p.text_primary))
                .children(bench::probe(format!("ext.day.all.{date}")))
                .child(if open {
                    t!("extensionViews:readLess")
                } else {
                    format!("+{hidden}")
                })
                .on_click(cx.listener(move |pane, _, _, cx| {
                    if !pane.ui.expanded.remove(&toggle) {
                        pane.ui.expanded.insert(toggle.clone());
                    }
                    cx.notify();
                })),
        )
    }
}
